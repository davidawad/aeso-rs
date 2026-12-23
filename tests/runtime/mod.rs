//! The runtime the async tests run on, built here instead of by
//! `#[tokio::test]`. The attribute needs tokio's `macros` feature, which only
//! a dev-dependency would add, and Cargo refuses `cargo test -p aeso` in a
//! workspace that takes this crate by git once the crate has a
//! dev-dependency. The `rt`, `net`, `io-util` and `time` features used here
//! already come with the client's reqwest and tokio.

use std::future::Future;

/// Runs `test` to completion on a new current-thread runtime with the I/O
/// and time drivers, the runtime `#[tokio::test]` builds.
pub fn block_on<F: Future>(test: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the test runtime builds")
        .block_on(test)
}
