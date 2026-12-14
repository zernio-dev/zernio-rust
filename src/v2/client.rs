use std::time::Duration;

use super::apis::configuration::Configuration;
use super::error::ZernioV2Error;
use super::middleware::ZernioV2Middleware;

pub const DEFAULT_BASE_URL: &str = "https://api.zernio.com/v2";
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

pub fn user_agent() -> String {
    format!("zernio-rust/{} (v2)", env!("CARGO_PKG_VERSION"))
}

#[derive(Debug, Clone)]
pub struct ClientBuilder {
    api_key: String,
    base_url: String,
    timeout: Duration,
}

impl ClientBuilder {
    pub fn new(api_key: impl Into<String>) -> Self {
        ClientBuilder {
            api_key: api_key.into(),
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
        }
    }

    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn build(self) -> Result<Configuration, ZernioV2Error> {
        let base_path = self.base_url.trim_end_matches('/').to_owned();
        let http_client = reqwest::Client::builder()
            .timeout(self.timeout)
            .user_agent(user_agent())
            .build()
            .map_err(|error| ZernioV2Error::from_transport(&error))?;
        let client = reqwest_middleware::ClientBuilder::new(http_client)
            .with(ZernioV2Middleware::new(&base_path))
            .build();
        Ok(Configuration {
            base_path,
            user_agent: Some(user_agent()),
            client,
            bearer_access_token: Some(self.api_key),
            ..Configuration::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_point_at_the_v2_api() {
        let configuration = ClientBuilder::new("sk_test").build().unwrap();
        assert_eq!(configuration.base_path, "https://api.zernio.com/v2");
        assert_eq!(
            configuration.bearer_access_token.as_deref(),
            Some("sk_test")
        );
        assert_eq!(
            configuration.user_agent,
            Some(format!("zernio-rust/{} (v2)", env!("CARGO_PKG_VERSION")))
        );
    }

    #[test]
    fn a_trailing_slash_on_the_base_url_is_dropped() {
        let configuration = ClientBuilder::new("sk_test")
            .base_url("http://localhost:3000/v2/")
            .build()
            .unwrap();
        assert_eq!(configuration.base_path, "http://localhost:3000/v2");
    }
}
