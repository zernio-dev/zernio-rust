#![cfg(feature = "v2")]

mod v2_support;

use v2_support::{CannedResponse, MockServer};
use zernio::v2::apis::accounts_api::{list_accounts, ListAccountsParams};
use zernio::v2::{ClientBuilder, ZernioV2Error};

#[tokio::test]
async fn a_generated_call_sends_the_bearer_key_and_parses_the_page() {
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
    let page = list_accounts(
        &configuration,
        ListAccountsParams {
            limit: Some(2),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert!(page.data.is_empty());
    assert!(!page.pagination.has_more);
    let recorded = server.recorded();
    assert_eq!(
        recorded[0].request_line,
        "GET /v2/accounts?limit=2 HTTP/1.1"
    );
    assert_eq!(recorded[0].header("authorization"), Some("Bearer sk_test"));
    assert_eq!(
        recorded[0].header("user-agent"),
        Some(format!("zernio-rust/{} (v2)", env!("CARGO_PKG_VERSION")).as_str())
    );
}

#[tokio::test]
async fn a_generated_call_error_converts_to_zernio_v2_error() {
    let server = MockServer::start(CannedResponse {
        status_line: "400 Bad Request",
        headers: vec![("x-request-id", "req_header_2")],
        body: r#"{"error":{"code":"invalid_request","type":"invalid_request_error","message":"Unknown query field notAField","param":"notAField","accepted":["limit","cursor"]}}"#,
    })
    .await;
    let configuration = ClientBuilder::new("sk_test")
        .base_url(&server.base_url)
        .build()
        .unwrap();
    let error = list_accounts(&configuration, ListAccountsParams::default())
        .await
        .map_err(ZernioV2Error::from)
        .expect_err("a 400 must be an error");
    assert_eq!(error.status, 400);
    assert_eq!(error.code, "invalid_request");
    assert_eq!(error.param.as_deref(), Some("notAField"));
    assert_eq!(error.request_id.as_deref(), Some("req_header_2"));
}
