use std::fmt;

use reqwest::header::HeaderMap;
use reqwest::StatusCode;
use serde::Deserialize;

use super::apis;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ErrorIssue {
    pub path: String,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ZernioV2Error {
    pub status: u16,
    pub code: String,
    pub error_type: String,
    pub message: String,
    pub param: Option<String>,
    pub issues: Vec<ErrorIssue>,
    pub accepted: Option<Vec<String>>,
    pub details: Option<serde_json::Value>,
    pub request_id: Option<String>,
    pub retryable: bool,
    pub doc_url: Option<String>,
}

#[derive(Deserialize)]
struct Envelope {
    error: Option<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EnvelopeFields {
    code: String,
    #[serde(rename = "type")]
    error_type: Option<String>,
    message: Option<String>,
    param: Option<String>,
    #[serde(default)]
    issues: Vec<ErrorIssue>,
    accepted: Option<Vec<String>>,
    details: Option<serde_json::Value>,
    request_id: Option<String>,
    #[serde(default)]
    retryable: bool,
    doc_url: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct ResponseParts<'a> {
    pub status: StatusCode,
    pub headers: &'a HeaderMap,
    pub body: &'a [u8],
}

struct ResponseOrigin {
    status: StatusCode,
    header_request_id: Option<String>,
}

impl ZernioV2Error {
    pub fn from_response_parts(parts: ResponseParts<'_>) -> Self {
        let ResponseParts {
            status,
            headers,
            body,
        } = parts;
        let header_request_id = headers
            .get("x-request-id")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let raw_error = serde_json::from_slice::<Envelope>(body)
            .ok()
            .and_then(|envelope| envelope.error);
        let fields = raw_error
            .clone()
            .and_then(|value| serde_json::from_value::<EnvelopeFields>(value).ok());
        let origin = ResponseOrigin {
            status,
            header_request_id,
        };
        match fields {
            Some(fields) => Self::from_envelope(origin, fields),
            None => Self::without_envelope(origin, raw_error),
        }
    }

    fn from_envelope(origin: ResponseOrigin, fields: EnvelopeFields) -> Self {
        let ResponseOrigin {
            status,
            header_request_id,
        } = origin;
        ZernioV2Error {
            status: status.as_u16(),
            code: fields.code,
            error_type: fields.error_type.unwrap_or_else(|| "api_error".to_owned()),
            message: fields
                .message
                .unwrap_or_else(|| format!("HTTP {}", status.as_u16())),
            param: fields.param,
            issues: fields.issues,
            accepted: fields.accepted,
            details: fields.details,
            request_id: fields.request_id.or(header_request_id),
            retryable: fields.retryable,
            doc_url: fields.doc_url,
        }
    }

    fn without_envelope(origin: ResponseOrigin, raw_error: Option<serde_json::Value>) -> Self {
        let ResponseOrigin {
            status,
            header_request_id,
        } = origin;
        let message = match raw_error {
            Some(serde_json::Value::String(text)) => text,
            _ => format!(
                "HTTP {} {}",
                status.as_u16(),
                status.canonical_reason().unwrap_or("")
            )
            .trim_end()
            .to_owned(),
        };
        Self::bare(BareError {
            status: status.as_u16(),
            code: format!("http_{}", status.as_u16()),
            error_type: "api_error",
            message,
            retryable: false,
        })
        .with_request_id(header_request_id)
    }

    fn bare(fields: BareError) -> Self {
        ZernioV2Error {
            status: fields.status,
            code: fields.code,
            error_type: fields.error_type.to_owned(),
            message: fields.message,
            param: None,
            issues: Vec::new(),
            accepted: None,
            details: None,
            request_id: None,
            retryable: fields.retryable,
            doc_url: None,
        }
    }

    fn with_request_id(mut self, request_id: Option<String>) -> Self {
        self.request_id = request_id;
        self
    }

    pub(crate) fn from_transport(error: &reqwest::Error) -> Self {
        let code = if error.is_timeout() {
            "timeout"
        } else {
            "network_error"
        };
        Self::bare(BareError {
            status: 0,
            code: code.to_owned(),
            error_type: "connection_error",
            message: format!("The API could not be reached: {error}"),
            retryable: false,
        })
    }

    fn client_side(code: &str, message: String) -> Self {
        Self::bare(BareError {
            status: 0,
            code: code.to_owned(),
            error_type: "client_error",
            message,
            retryable: false,
        })
    }

    fn from_middleware(error: reqwest_middleware::Error) -> Self {
        match error {
            reqwest_middleware::Error::Reqwest(transport) => Self::from_transport(&transport),
            reqwest_middleware::Error::Middleware(inner) => match inner.downcast::<ZernioV2Error>()
            {
                Ok(typed) => typed,
                Err(other) => Self::client_side("middleware_error", other.to_string()),
            },
        }
    }

    fn from_generated_response<T>(response: apis::ResponseContent<T>) -> Self {
        Self::from_response_parts(ResponseParts {
            status: response.status,
            headers: &HeaderMap::new(),
            body: response.content.as_bytes(),
        })
    }
}

struct BareError {
    status: u16,
    code: String,
    error_type: &'static str,
    message: String,
    retryable: bool,
}

impl<T> From<apis::Error<T>> for ZernioV2Error {
    fn from(error: apis::Error<T>) -> Self {
        match error {
            apis::Error::ReqwestMiddleware(inner) => Self::from_middleware(inner),
            apis::Error::Reqwest(transport) => Self::from_transport(&transport),
            apis::Error::ResponseError(response) => Self::from_generated_response(response),
            apis::Error::Serde(decode) => Self::client_side("decode_error", decode.to_string()),
            apis::Error::Io(io) => Self::client_side("io_error", io.to_string()),
        }
    }
}

impl fmt::Display for ZernioV2Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.status > 0 {
            write!(
                formatter,
                "zernio v2: HTTP {} {}: {}",
                self.status, self.code, self.message
            )?;
        } else {
            write!(formatter, "zernio v2: {} ({})", self.message, self.code)?;
        }
        match &self.request_id {
            Some(request_id) => write!(formatter, " [request {request_id}]"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for ZernioV2Error {}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    fn headers_with_request_id(request_id: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("x-request-id", HeaderValue::from_str(request_id).unwrap());
        headers
    }

    #[test]
    fn parses_every_envelope_field() {
        let body = br#"{"error":{"code":"invalid_request","type":"invalid_request_error","message":"Unknown field","param":"notAField","issues":[{"path":"notAField","code":"unrecognized_keys","message":"Unrecognized key"}],"accepted":["limit","cursor"],"details":{"scope":"minute"},"requestId":"req_body","retryable":true,"docUrl":"https://docs.zernio.com/errors#invalid_request"}}"#;
        let error = ZernioV2Error::from_response_parts(ResponseParts {
            status: StatusCode::BAD_REQUEST,
            headers: &headers_with_request_id("req_header"),
            body,
        });
        assert_eq!(error.status, 400);
        assert_eq!(error.code, "invalid_request");
        assert_eq!(error.error_type, "invalid_request_error");
        assert_eq!(error.message, "Unknown field");
        assert_eq!(error.param.as_deref(), Some("notAField"));
        assert_eq!(error.issues.len(), 1);
        assert_eq!(
            error.accepted,
            Some(vec!["limit".to_owned(), "cursor".to_owned()])
        );
        assert_eq!(error.details, Some(serde_json::json!({"scope": "minute"})));
        assert_eq!(error.request_id.as_deref(), Some("req_body"));
        assert!(error.retryable);
        assert_eq!(
            error.doc_url.as_deref(),
            Some("https://docs.zernio.com/errors#invalid_request")
        );
    }

    #[test]
    fn falls_back_to_the_request_id_header() {
        let body = br#"{"error":{"code":"not_found","type":"invalid_request_error","message":"No such post"}}"#;
        let error = ZernioV2Error::from_response_parts(ResponseParts {
            status: StatusCode::NOT_FOUND,
            headers: &headers_with_request_id("req_header"),
            body,
        });
        assert_eq!(error.request_id.as_deref(), Some("req_header"));
        assert!(!error.retryable);
    }

    #[test]
    fn a_body_without_envelope_gets_an_http_code() {
        let error = ZernioV2Error::from_response_parts(ResponseParts {
            status: StatusCode::BAD_GATEWAY,
            headers: &headers_with_request_id("req_gateway"),
            body: b"<html>bad gateway</html>",
        });
        assert_eq!(error.status, 502);
        assert_eq!(error.code, "http_502");
        assert_eq!(error.error_type, "api_error");
        assert_eq!(error.message, "HTTP 502 Bad Gateway");
        assert_eq!(error.request_id.as_deref(), Some("req_gateway"));
    }

    #[test]
    fn a_string_error_becomes_the_message() {
        let error = ZernioV2Error::from_response_parts(ResponseParts {
            status: StatusCode::UNAUTHORIZED,
            headers: &HeaderMap::new(),
            body: br#"{"error":"Invalid API key"}"#,
        });
        assert_eq!(error.code, "http_401");
        assert_eq!(error.message, "Invalid API key");
        assert_eq!(error.request_id, None);
    }

    #[test]
    fn display_names_status_code_and_request() {
        let error = ZernioV2Error::from_response_parts(ResponseParts {
            status: StatusCode::CONFLICT,
            headers: &headers_with_request_id("req_1"),
            body: br#"{"error":{"code":"duplicate_content","type":"conflict_error","message":"Already posted"}}"#,
        });
        assert_eq!(
            error.to_string(),
            "zernio v2: HTTP 409 duplicate_content: Already posted [request req_1]"
        );
    }
}
