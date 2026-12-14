## v2

The crate also ships a client for the Zernio API v2 as the `zernio::v2` module, generated from https://zernio.com/openapi-v2.sdk.json. The v1 client (`zernio::apis` and `zernio::models`) keeps its paths and stays in the default features; 0.1.0 regenerates it with openapi-generator 7.23.0, which renames or merges some of its types and moves it to reqwest 0.13.

### Install

The v1 client is the default feature `v1`; v2 is the feature `v2`. Each is a large amount of generated code, so enable only the one you use:

```toml
[dependencies]
zernio = { version = "0.1", default-features = false, features = ["rustls", "v2"] }
```

Use `features = ["v2"]` without `default-features = false` to get v1 and v2 together. With `default-features = false`, add `"v1"` to keep `zernio::apis` and `zernio::models`.

### Create the v2 client

```rust
use zernio::v2::ClientBuilder;

let configuration = ClientBuilder::new(std::env::var("ZERNIO_API_KEY")?).build()?;
```

`ClientBuilder` uses `https://api.zernio.com/v2`, the same Bearer API key as v1, a 60 s timeout and the user agent `zernio-rust/<version> (v2)`. Change them with `.base_url(...)` and `.timeout(...)`.

### List with a cursor

```rust
use zernio::v2::apis::accounts_api::{list_accounts, ListAccountsParams};
use zernio::v2::{CursorPage, CursorWalk, ZernioV2Error};

let mut walk = CursorWalk::new(|cursor| {
    let configuration = &configuration;
    async move {
        let page = list_accounts(configuration, ListAccountsParams { limit: Some(50), cursor, ..Default::default() })
            .await
            .map_err(ZernioV2Error::from)?;
        Ok::<_, ZernioV2Error>(CursorPage {
            items: page.data,
            next_cursor: page.pagination.next_cursor,
            has_more: page.pagination.has_more,
        })
    }
});
while let Some(accounts) = walk.next_page().await {
    for account in accounts? {
        println!("{}", account.id);
    }
}
```

`CursorWalk` follows `pagination.nextCursor` while `hasMore` is true and stops if a cursor repeats. `collect_all()` reads every page into one `Vec`.

### Writes: the idempotency key is automatic

```rust
use zernio::v2::apis::account_groups_api::{create_account_group, CreateAccountGroupParams};
use zernio::v2::models::CreateAccountGroupRequest;

let group = create_account_group(&configuration, CreateAccountGroupParams {
    create_account_group_request: CreateAccountGroupRequest::new("Marketing".into(), vec![account_id]),
    idempotency_key: None,
})
.await
.map_err(ZernioV2Error::from)?;
```

On every operation whose spec says `x-idempotency: required`, the client sends a random `Idempotency-Key` when you pass none. Pass your own key to make a retry of the same write safe across processes.

### Errors

Every non-2xx answer is a `ZernioV2Error` parsed from the v2 error envelope. Convert the generated error with `ZernioV2Error::from` (or `?` in a function returning `ZernioV2Error`):

```rust
match list_accounts(&configuration, ListAccountsParams::default()).await.map_err(ZernioV2Error::from) {
    Ok(page) => println!("{} accounts", page.data.len()),
    Err(error) if error.retryable => eprintln!("retry later: {} ({:?})", error.code, error.request_id),
    Err(error) => eprintln!("{} {}: {} [{:?}]", error.status, error.code, error.message, error.request_id),
}
```

`ZernioV2Error` carries `status`, `code`, `error_type`, `message`, `param`, `issues`, `accepted`, `details`, `request_id` (from the body or the `x-request-id` header), `retryable` and `doc_url`. Connection failures have `status` 0 and `error_type` `connection_error`.
