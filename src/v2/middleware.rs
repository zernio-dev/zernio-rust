use reqwest::header::{HeaderName, HeaderValue};
use reqwest::{Request, Response};
use reqwest_middleware::{Middleware, Next};

use super::error::{ResponseParts, ZernioV2Error};
use super::operations::find_operation;

const IDEMPOTENCY_KEY: HeaderName = HeaderName::from_static("idempotency-key");

#[derive(Debug, Clone)]
pub struct ZernioV2Middleware {
    base_path: String,
}

impl ZernioV2Middleware {
    pub fn new(base_url: &str) -> Self {
        let base_path = url::Url::parse(base_url)
            .map(|parsed| parsed.path().trim_end_matches('/').to_owned())
            .unwrap_or_default();
        ZernioV2Middleware { base_path }
    }

    fn add_idempotency_key(&self, request: &mut Request) {
        if request.headers().contains_key(&IDEMPOTENCY_KEY) {
            return;
        }
        let path = request.url().path();
        let operation_path = path.strip_prefix(&self.base_path).unwrap_or(path);
        let requires_key = find_operation(request.method().as_str(), operation_path)
            .is_some_and(|operation| operation.idempotency_required);
        if !requires_key {
            return;
        }
        let key = uuid::Uuid::new_v4().to_string();
        if let Ok(value) = HeaderValue::from_str(&key) {
            request.headers_mut().insert(IDEMPOTENCY_KEY, value);
        }
    }
}

#[async_trait::async_trait]
impl Middleware for ZernioV2Middleware {
    async fn handle(
        &self,
        mut request: Request,
        extensions: &mut http::Extensions,
        next: Next<'_>,
    ) -> reqwest_middleware::Result<Response> {
        self.add_idempotency_key(&mut request);
        let response = next.run(request, extensions).await?;
        if response.status().is_success() {
            return Ok(response);
        }
        let failure = error_from_response(response).await;
        Err(reqwest_middleware::Error::Middleware(anyhow::Error::new(
            failure,
        )))
    }
}

async fn error_from_response(response: Response) -> ZernioV2Error {
    let status = response.status();
    let headers = response.headers().clone();
    let body = response.bytes().await.unwrap_or_default();
    ZernioV2Error::from_response_parts(ResponseParts {
        status,
        headers: &headers,
        body: &body,
    })
}
