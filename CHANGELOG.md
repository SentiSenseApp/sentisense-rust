# Changelog

All notable changes to this crate are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-13

### Added

- First release: an async client for the SentiSense API covering stocks (including the trailing
  and forward P/E from `stocks().fundamentals_pe()`), documents and stories, entity metrics, news
  signals, the SentiSense Rating, insights, insider trades, congressional trades, 13F holdings and
  flows, analyst ratings, earnings and the earnings calendar, options, ETFs, the screener, Market
  Mood, the market summary, indexes, trackers and the ontology.
- Typed response models, including `StoryDetail`, `HistoricalRevenue` and `InstitutionDetail`,
  that keep unknown fields in `extra`, and the preview envelope `PreviewResponse<T>` for
  endpoints that shorten their answer on the free plan.
- `client.health()` checks the connection and the key with one request and never returns an
  error.
- Retries for the per-minute `429`, server errors, dropped connections and timeouts that honour
  `Retry-After`, and a wait-and-retry for deep chart history (HTTP 202).
- One `Error` type carrying the HTTP status and the API's error code, with `Error::Network` for
  failures with no HTTP response, whose `code()` names the cause (`"timeout"`, `"ENOTFOUND"`,
  `"ECONNREFUSED"`, ...).
- A `Transport` trait for plugging in another HTTP stack.
- Requires Rust 1.88 or newer.
