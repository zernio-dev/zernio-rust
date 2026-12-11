#![cfg(feature = "v2")]

use std::collections::HashSet;

use zernio::v2::apis::accounts_api::{list_accounts, ListAccountsParams};
use zernio::v2::apis::configuration::Configuration;
use zernio::v2::{ClientBuilder, CursorPage, CursorWalk, ZernioV2Error};

fn production_configuration() -> Option<Configuration> {
    let api_key = std::env::var("ZERNIO_V2_API_KEY").ok()?;
    let mut builder = ClientBuilder::new(api_key);
    if let Ok(base_url) = std::env::var("ZERNIO_V2_BASE_URL") {
        builder = builder.base_url(base_url);
    }
    Some(builder.build().unwrap())
}

#[tokio::test]
async fn conformance_lists_accounts_with_limit_two() {
    let Some(configuration) = production_configuration() else {
        eprintln!("skipped: ZERNIO_V2_API_KEY is not set");
        return;
    };
    let page = list_accounts(
        &configuration,
        ListAccountsParams {
            limit: Some(2),
            ..Default::default()
        },
    )
    .await
    .map_err(ZernioV2Error::from)
    .unwrap();
    assert!(page.data.len() <= 2);
    eprintln!(
        "listed {} accounts, hasMore={}",
        page.data.len(),
        page.pagination.has_more
    );
}

#[tokio::test]
async fn conformance_cursor_walk_of_two_pages_has_no_overlap() {
    let Some(configuration) = production_configuration() else {
        eprintln!("skipped: ZERNIO_V2_API_KEY is not set");
        return;
    };
    let mut walk = CursorWalk::new(|cursor| {
        let configuration = &configuration;
        async move {
            let page = list_accounts(
                configuration,
                ListAccountsParams {
                    limit: Some(2),
                    cursor,
                    ..Default::default()
                },
            )
            .await
            .map_err(ZernioV2Error::from)?;
            Ok::<_, ZernioV2Error>(CursorPage {
                items: page.data,
                next_cursor: page.pagination.next_cursor,
                has_more: page.pagination.has_more,
            })
        }
    });
    let mut seen = HashSet::new();
    let mut pages = 0;
    while pages < 2 {
        let Some(accounts) = walk.next_page().await else {
            break;
        };
        pages += 1;
        for account in accounts.unwrap() {
            assert!(
                seen.insert(account.id.clone()),
                "account {} came back twice",
                account.id
            );
        }
    }
    eprintln!("walked {pages} page(s), {} distinct accounts", seen.len());
}

#[tokio::test]
async fn conformance_unknown_query_field_is_a_typed_400() {
    let Some(configuration) = production_configuration() else {
        eprintln!("skipped: ZERNIO_V2_API_KEY is not set");
        return;
    };
    let failure = configuration
        .client
        .get(format!(
            "{}/accounts?limit=2&notARealField=1",
            configuration.base_path
        ))
        .bearer_auth(configuration.bearer_access_token.clone().unwrap())
        .send()
        .await
        .expect_err("an unknown query field must be refused");
    let reqwest_middleware::Error::Middleware(inner) = failure else {
        panic!("expected a middleware error");
    };
    let error = inner.downcast::<ZernioV2Error>().expect("ZernioV2Error");
    assert_eq!(error.status, 400);
    assert!(!error.code.is_empty());
    assert!(error.request_id.is_some());
    eprintln!(
        "400 {} {} requestId={:?}",
        error.code, error.message, error.request_id
    );
}
