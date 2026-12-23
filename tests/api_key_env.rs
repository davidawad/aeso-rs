//! `Client::from_env` and `ClientBuilder::api_key_from_env` take the key from
//! the `AESO_API_KEY` environment variable unless the builder already has one.
//! One test, because the cases set a process-wide variable; every value here
//! is a fake.
#![allow(
    clippy::expect_used,
    reason = "tests panic on purpose; a failed expect is the test failure"
)]

mod runtime;
#[expect(dead_code, reason = "this test uses only part of the shared server")]
mod support;

use aeso::{Client, ClientBuilder, DateRange, Error, RetryPolicy, API_KEY_ENV};
use support::{serve, Canned};

const BUILDER_KEY: &str = "fake-aeso-key-from-builder";
const ENV_KEY: &str = "fake-aeso-key-from-environment";
const POOL_PATH: &str = "/public/poolprice-api/v1.1/price/poolPrice";

/// The key a client built from `builder` sends, seen by a local server.
async fn sent_key(builder: ClientBuilder) -> Option<String> {
    let server = serve(vec![(POOL_PATH, vec![Canned::ok("{}")])]).await;
    let client = builder
        .base_url(&server.base)
        .retry(RetryPolicy {
            max_attempts: 1,
            ..RetryPolicy::default()
        })
        .build()
        .expect("client builds");
    let day = chrono::NaiveDate::from_ymd_opt(2026, 11, 16).expect("date");
    let _ = client.pool_price(DateRange::day(day)).await;
    server.requests()[0].header("api-key").map(str::to_owned)
}

fn assert_missing_key() {
    let err = Client::from_env().expect_err("no key anywhere");
    assert!(matches!(err, Error::MissingApiKey), "{err:?}");
    let err = Client::builder()
        .api_key_from_env()
        .build()
        .expect_err("no key anywhere");
    assert!(matches!(err, Error::MissingApiKey), "{err:?}");
}

#[test]
fn builder_key_then_environment_then_missing_key() {
    runtime::block_on(async {
        // The environment.
        std::env::set_var(API_KEY_ENV, ENV_KEY);
        assert_eq!(
            sent_key(Client::builder().api_key_from_env())
                .await
                .as_deref(),
            Some(ENV_KEY)
        );
        assert!(Client::from_env().is_ok());

        // A key set on the builder wins over the variable.
        assert_eq!(
            sent_key(Client::builder().api_key(BUILDER_KEY).api_key_from_env())
                .await
                .as_deref(),
            Some(BUILDER_KEY)
        );

        // An empty variable is no key.
        std::env::set_var(API_KEY_ENV, "");
        assert_missing_key();

        // Neither.
        std::env::remove_var(API_KEY_ENV);
        assert_missing_key();
        assert_eq!(
            sent_key(Client::builder().api_key(BUILDER_KEY).api_key_from_env())
                .await
                .as_deref(),
            Some(BUILDER_KEY)
        );
    });
}
