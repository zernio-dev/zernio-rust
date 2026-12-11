#![cfg(feature = "v2")]

mod v2_support;

use v2_support::{CannedResponse, MockServer};
use zernio::v2::{ClientBuilder, ZernioV2Error};

fn created() -> CannedResponse {
    CannedResponse {
        status_line: "201 Created",
        headers: vec![],
        body: r#"{"data":{"id":"grp_1"}}"#,
    }
}

fn is_uuid_v4(value: &str) -> bool {
    uuid::Uuid::parse_str(value).is_ok_and(|parsed| parsed.get_version_num() == 4)
}

#[tokio::test]
async fn a_write_that_requires_idempotency_gets_a_uuid_key() {
    let server = MockServer::start(created()).await;
    let configuration = ClientBuilder::new("sk_test")
        .base_url(&server.base_url)
        .build()
        .unwrap();
    configuration
        .client
        .post(format!("{}/accounts/groups", configuration.base_path))
        .body("{}")
        .send()
        .await
        .unwrap();
    let recorded = server.recorded();
    assert_eq!(recorded.len(), 1);
    let key = recorded[0]
        .header("idempotency-key")
        .expect("idempotency key");
    assert!(is_uuid_v4(key), "not a UUID v4: {key}");
}

#[tokio::test]
async fn every_call_gets_its_own_key() {
    let server = MockServer::start(created()).await;
    let configuration = ClientBuilder::new("sk_test")
        .base_url(&server.base_url)
        .build()
        .unwrap();
    for _ in 0..2 {
        configuration
            .client
            .post(format!("{}/accounts/groups", configuration.base_path))
            .body("{}")
            .send()
            .await
            .unwrap();
    }
    let keys: Vec<String> = server
        .recorded()
        .iter()
        .map(|request| request.header("idempotency-key").unwrap().to_owned())
        .collect();
    assert_eq!(keys.len(), 2);
    assert_ne!(keys[0], keys[1]);
}

#[tokio::test]
async fn the_caller_key_wins() {
    let server = MockServer::start(created()).await;
    let configuration = ClientBuilder::new("sk_test")
        .base_url(&server.base_url)
        .build()
        .unwrap();
    configuration
        .client
        .post(format!("{}/accounts/groups", configuration.base_path))
        .header("Idempotency-Key", "caller-key-1")
        .body("{}")
        .send()
        .await
        .unwrap();
    let recorded = server.recorded();
    assert_eq!(recorded[0].header("idempotency-key"), Some("caller-key-1"));
}

#[tokio::test]
async fn reads_get_no_idempotency_key_and_carry_the_v2_user_agent() {
    let server = MockServer::start(CannedResponse {
        status_line: "200 OK",
        headers: vec![],
        body: r#"{"data":[],"pagination":{"nextCursor":null,"hasMore":false}}"#,
    })
    .await;
    let configuration = ClientBuilder::new("sk_test")
        .base_url(&server.base_url)
        .build()
        .unwrap();
    configuration
        .client
        .get(format!("{}/accounts", configuration.base_path))
        .send()
        .await
        .unwrap();
    let recorded = server.recorded();
    assert_eq!(recorded[0].header("idempotency-key"), None);
    assert_eq!(
        recorded[0].header("user-agent"),
        Some(format!("zernio-rust/{} (v2)", env!("CARGO_PKG_VERSION")).as_str())
    );
}

#[tokio::test]
async fn a_non_2xx_answer_becomes_a_zernio_v2_error() {
    let server = MockServer::start(CannedResponse {
        status_line: "429 Too Many Requests",
        headers: vec![("x-request-id", "req_header_1")],
        body: r#"{"error":{"code":"rate_limited","type":"rate_limit_error","message":"Slow down","details":{"scope":"minute","limit":60,"retryAfterSeconds":3},"retryable":true}}"#,
    })
    .await;
    let configuration = ClientBuilder::new("sk_test")
        .base_url(&server.base_url)
        .build()
        .unwrap();
    let failure = configuration
        .client
        .get(format!("{}/accounts", configuration.base_path))
        .send()
        .await
        .expect_err("a 429 must be an error");
    let reqwest_middleware::Error::Middleware(inner) = failure else {
        panic!("expected a middleware error");
    };
    let error = inner.downcast::<ZernioV2Error>().expect("ZernioV2Error");
    assert_eq!(error.status, 429);
    assert_eq!(error.code, "rate_limited");
    assert!(error.retryable);
    assert_eq!(error.request_id.as_deref(), Some("req_header_1"));
}
