//! Official Rust SDK for the [SentiSense](https://sentisense.ai) market intelligence API.
//!
//! Stock sentiment and the SentiSense Score, news and AI-curated stories, insider (Form 4) and
//! congressional (STOCK Act) trades, institutional 13F holdings, end-of-day options
//! positioning, analyst ratings, earnings, the SentiSense Rating, a screener, and market-wide
//! mood, all behind one async client.
//!
//! ```no_run
//! # async fn run() -> sentisense::Result<()> {
//! use sentisense::Client;
//!
//! // Reads SENTISENSE_API_KEY; get a free key at https://app.sentisense.ai/get-api-key
//! let client = Client::from_env()?;
//!
//! let quote = client.stocks().quote("AAPL").await?;
//! println!("{} last {:?}", quote.ticker, quote.current_price);
//!
//! // Tier-gated endpoints return the preview envelope: rows are in `data`.
//! let trades = client.insider().trades("NVDA", None).await?;
//! match trades.total_count {
//!     Some(total) => println!("{} of {total} trades", trades.data.len()),
//!     None => println!("{} trades", trades.data.len()), // a missing total means "all of them"
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Shape of the API
//!
//! - Each area of the API is a resource on [`Client`]: `client.stocks()`,
//!   `client.insider()`, `client.analyst()` and so on. Every call is `async` and returns
//!   [`Result`].
//! - Optional parameters go in an options struct built with `new()` and setters, or `None`:
//!   `client.stocks().chart("AAPL", GetChartOptions::new().timeframe("1Y"))`.
//! - For [`PreviewResponse`], check `is_preview`, read rows from `data`, and compare with
//!   `total_count`. Pulse puts preview fields directly beside `rows` or `products`.
//! - Models live in [`types`]. Fields the API adds later are kept in each model's `extra` map.
//!   Read one with [`JsonField::json_field`], which also finds it once a later version types it.
//! - Entity ids read `kb-person-65`, whichever spelling the API sent. Methods that take an id
//!   accept that and the older `kb/person/65`.
//!
//! # Versions
//!
//! From 1.0.0 on, a name or a shape is removed only in a new major version. A minor version can
//! add methods, fields and enum variants, which is why the models and errors are
//! `#[non_exhaustive]`, and can raise the minimum Rust version.
//!
//! # Retries and errors
//!
//! Calls retry the per-minute `429`, server errors and network failures (no response at all),
//! three times by default, honouring `Retry-After`, with exponential backoff and jitter
//! otherwise. They never retry `quota_exceeded`, because waiting does not refill a monthly
//! allowance, or a refused connection or unknown host, which would only fail again. Long charts (`10Y`,
//! `MAX`) can answer `202` the first time a rarely requested stock is asked for; the client
//! waits and retries that too, so a chart that succeeds always carries the range you asked
//! for. Set [`ClientBuilder::max_retries`] to 0 to handle all of this yourself. Every failure
//! is an [`Error`]; API errors carry the HTTP status and the body's `error` code, and a request
//! that never got a response is an [`Error::Network`] with a `code` such as `"timeout"`.
//! [`Client::health`] checks the key and the connection without returning an error.
//!
//! # Not financial advice
//!
//! The data and AI-generated content this API returns are for informational and educational
//! purposes only. They are not financial, investment or trading advice.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod availability;
mod client;
mod de;
mod error;
mod json_field;
mod preview;
mod request;
pub mod resources;
mod transport;
pub mod types;

pub use availability::FieldError;
pub use client::{
    Client, ClientBuilder, HealthStatus, API_KEY_ENV, DEFAULT_BASE_URL, DEFAULT_CONNECT_TIMEOUT,
    DEFAULT_MAX_RETRIES, DEFAULT_TIMEOUT,
};
pub use de::DecodeIssue;
pub use error::{BoxError, Error, ErrorBody, ErrorCoverage, ErrorSuggestion, ErrorUpgrade, Result};
pub use json_field::JsonField;
pub use preview::PreviewResponse;
pub use transport::{
    HttpMethod, HttpRequest, HttpResponse, ReqwestTransport, Transport, TransportFuture,
};
