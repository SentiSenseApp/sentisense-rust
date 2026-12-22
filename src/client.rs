//! The client: configuration, request building, retries and error mapping.

use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::sync::Arc;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Serialize;
use url::Url;

use crate::error::{
    network_code, network_reason, network_retries, BoxError, Error, ErrorBody, Result,
};
use crate::resources::{
    Analyst, Calendar, Documents, Earnings, EntityMetrics, Etfs, Indexes, Insider, Insights,
    Institutional, MarketMoodResource, MarketSummaryResource, NewsSignals, Ontology, Options,
    Politicians, Pulse, Screener, Stocks, Trackers,
};
use crate::transport::{HttpMethod, HttpRequest, HttpResponse, ReqwestTransport, Transport};

/// The production API.
pub const DEFAULT_BASE_URL: &str = "https://app.sentisense.ai";
/// How long one request may take, connection and body included.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
/// How long connecting may take.
pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Retries after the first attempt.
pub const DEFAULT_MAX_RETRIES: u32 = 3;
/// The environment variable the key is read from when none is passed.
pub const API_KEY_ENV: &str = "SENTISENSE_API_KEY";

pub(crate) const API_KEY_HEADER: &str = "X-SentiSense-API-Key";
const VERSION: &str = env!("CARGO_PKG_VERSION");

const BASE_DELAY_MS: u64 = 1_000;
const MAX_DELAY_MS: u64 = 60_000;
/// Used when a 202 arrives without a usable `Retry-After`.
const DEEP_HISTORY_FALLBACK_WAIT_S: f64 = 3.0;
/// Upper bounds on any server-supplied `Retry-After`. Rate limiting gets the longer ceiling
/// because a genuine limit window is legitimately minutes, while a deep-history warm-up is
/// seconds. Without a ceiling an oversized value strands the caller indefinitely.
const MAX_DEEP_HISTORY_WAIT_S: f64 = 30.0;
const MAX_RATE_LIMIT_WAIT_S: f64 = 120.0;
const RATE_LIMIT_FALLBACK_WAIT_S: f64 = 60.0;
/// The 429 codes no wait inside this process can clear: the monthly allowance and the
/// daily cap of a temporary key. Retrying either only stalls the caller.
const NON_RETRYABLE_429_CODES: [&str; 2] = ["quota_exceeded", "key_limit_reached"];

/// The SentiSense API client.
///
/// Cheap to clone: clones share one connection pool. Each area of the API hangs off the
/// client as a resource, so calls read `client.stocks().quote("AAPL").await`.
///
/// ```no_run
/// # async fn run() -> sentisense::Result<()> {
/// let client = sentisense::Client::from_env()?;
/// let quote = client.stocks().quote("AAPL").await?;
/// println!("{} {:?}", quote.ticker, quote.current_price);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Client {
    inner: Arc<Inner>,
}

struct Inner {
    strict: bool,
    issues: std::sync::Mutex<crate::de::IssueQueue>,
    base_url: Url,
    api_key: String,
    timeout: Duration,
    max_retries: u32,
    user_agent: String,
    transport: Arc<dyn Transport>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.inner.base_url.as_str())
            .field("api_key", &"<redacted>")
            .field("timeout", &self.inner.timeout)
            .field("max_retries", &self.inner.max_retries)
            .field("user_agent", &self.inner.user_agent)
            .finish()
    }
}

/// Builds a [`Client`].
///
/// ```no_run
/// # fn run() -> sentisense::Result<()> {
/// use std::time::Duration;
///
/// let client = sentisense::Client::builder()
///     .api_key("your-key")
///     .timeout(Duration::from_secs(20))
///     .max_retries(5)
///     .user_agent_suffix("my-bot/1.4")
///     .build()?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Default)]
pub struct ClientBuilder {
    strict: bool,
    api_key: Option<String>,
    base_url: Option<String>,
    timeout: Option<Duration>,
    connect_timeout: Option<Duration>,
    max_retries: Option<u32>,
    user_agent_suffix: Option<String>,
    transport: Option<Arc<dyn Transport>>,
}

impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("connect_timeout", &self.connect_timeout)
            .field("max_retries", &self.max_retries)
            .field("user_agent_suffix", &self.user_agent_suffix)
            .field("transport", &self.transport.as_ref().map(|_| "custom"))
            .finish()
    }
}

impl ClientBuilder {
    /// Reject a successful response on the first decoding issue. Missing optional
    /// values, unknown fields and withheld values remain valid.
    pub fn strict(mut self, strict: bool) -> Self {
        self.strict = strict;
        self
    }

    /// The key sent as `X-SentiSense-API-Key`. Surrounding whitespace is trimmed. When unset,
    /// empty or whitespace-only, `SENTISENSE_API_KEY` is read from the environment.
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// The API host, `https://app.sentisense.ai` by default. Trailing slashes are ignored, and
    /// every API path is resolved against the host, so a path on the base URL is not kept.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// How long one request may take, connection and body included. 30 seconds by default.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// How long connecting may take. 10 seconds by default. Applies to the default transport.
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = Some(timeout);
        self
    }

    /// Retries after the first attempt, 3 by default, for GET and POST alike. Rate limits,
    /// server errors and network failures (no response at all) are retried. Set 0 to handle
    /// them yourself.
    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = Some(retries);
        self
    }

    /// An extra token appended to the `User-Agent` after `sentisense-rust/{version}`.
    ///
    /// Use it to say what is calling on top of the SDK, so your traffic is legible in your own
    /// logs and in ours: a tool name and version (`"my-bot/1.4"`), and optionally an agent
    /// label (`"agent/research-desk"`). Carriage returns and newlines are collapsed to spaces,
    /// and an empty or whitespace-only value is ignored.
    pub fn user_agent_suffix(mut self, suffix: impl Into<String>) -> Self {
        self.user_agent_suffix = Some(suffix.into());
        self
    }

    /// Send requests through this transport instead of the default `reqwest` one.
    pub fn transport(mut self, transport: impl Transport) -> Self {
        self.transport = Some(Arc::new(transport));
        self
    }

    /// Build the client.
    ///
    /// Fails with [`Error::MissingApiKey`] when no key was given and `SENTISENSE_API_KEY` is
    /// unset or empty, before any request is made.
    pub fn build(self) -> Result<Client> {
        let api_key = resolve_api_key(self.api_key.as_deref(), std::env::var(API_KEY_ENV).ok())
            .ok_or(Error::MissingApiKey)?;
        if api_key.contains(['\r', '\n']) {
            return Err(Error::Config(
                "the API key contains a line break".to_owned(),
            ));
        }
        let raw_base = self.base_url.as_deref().unwrap_or(DEFAULT_BASE_URL);
        let base_url = Url::parse(raw_base.trim_end_matches('/'))
            .map_err(|e| Error::Config(format!("invalid base URL {raw_base:?}: {e}")))?;
        if base_url.cannot_be_a_base() || !matches!(base_url.scheme(), "http" | "https") {
            return Err(Error::Config(format!(
                "invalid base URL {raw_base:?}: expected an http or https URL"
            )));
        }
        let transport: Arc<dyn Transport> = match self.transport {
            Some(t) => t,
            None => Arc::new(
                ReqwestTransport::new(self.connect_timeout.unwrap_or(DEFAULT_CONNECT_TIMEOUT))
                    .map_err(|e| Error::Config(format!("could not start the HTTP client: {e}")))?,
            ),
        };
        Ok(Client {
            inner: Arc::new(Inner {
                strict: self.strict,
                issues: std::sync::Mutex::default(),
                base_url,
                api_key,
                timeout: self.timeout.unwrap_or(DEFAULT_TIMEOUT),
                max_retries: self.max_retries.unwrap_or(DEFAULT_MAX_RETRIES),
                user_agent: user_agent(self.user_agent_suffix.as_deref()),
                transport,
            }),
        })
    }
}

/// An explicit key wins when it is non-empty after trimming; otherwise the environment's,
/// trimmed, when non-empty.
fn resolve_api_key(explicit: Option<&str>, env: Option<String>) -> Option<String> {
    if let Some(key) = explicit.map(str::trim).filter(|k| !k.is_empty()) {
        return Some(key.to_owned());
    }
    env.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// `sentisense-rust/{version}`, plus the caller's suffix with line breaks collapsed.
fn user_agent(suffix: Option<&str>) -> String {
    let base = format!("sentisense-rust/{VERSION}");
    let suffix = suffix
        .map(|s| {
            s.split(['\r', '\n'])
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .map(|s| s.trim().to_owned())
        .unwrap_or_default();
    if suffix.is_empty() {
        base
    } else {
        format!("{base} {suffix}")
    }
}

impl Client {
    /// A client with this API key and the defaults.
    pub fn new(api_key: impl Into<String>) -> Result<Client> {
        Client::builder().api_key(api_key).build()
    }

    /// A client reading its key from `SENTISENSE_API_KEY`.
    pub fn from_env() -> Result<Client> {
        Client::builder().build()
    }

    /// A builder for timeouts, retries, base URL, User-Agent suffix and transport.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Stock prices, quotes, profiles, fundamentals, charts, KPIs, options and the Rating.
    pub fn stocks(&self) -> Stocks<'_> {
        Stocks::new(self)
    }

    /// Documents and AI-curated news stories.
    pub fn documents(&self) -> Documents<'_> {
        Documents::new(self)
    }

    /// ETF discovery, quotes, holdings and holdings-weighted aggregates.
    pub fn etfs(&self) -> Etfs<'_> {
        Etfs::new(self)
    }

    /// Institutional 13F holdings and flows.
    pub fn institutional(&self) -> Institutional<'_> {
        Institutional::new(self)
    }

    /// Insider trading from SEC Form 4 filings.
    pub fn insider(&self) -> Insider<'_> {
        Insider::new(self)
    }

    /// Congressional STOCK Act trading disclosures.
    pub fn politicians(&self) -> Politicians<'_> {
        Politicians::new(self)
    }

    /// AI-generated insights.
    pub fn insights(&self) -> Insights<'_> {
        Insights::new(self)
    }

    /// Wall Street analyst coverage, consensus, actions and estimates.
    pub fn analyst(&self) -> Analyst<'_> {
        Analyst::new(self)
    }

    /// Time-series metrics for stocks and entities.
    pub fn entity_metrics(&self) -> EntityMetrics<'_> {
        EntityMetrics::new(self)
    }

    /// News signals: daily counts of news headlines by event category and by headline score.
    pub fn news_signals(&self) -> NewsSignals<'_> {
        NewsSignals::new(self)
    }

    /// Market Mood and the sentiment rollups.
    pub fn market_mood(&self) -> MarketMoodResource<'_> {
        MarketMoodResource::new(self)
    }

    /// The AI-generated market summary.
    pub fn market_summary(&self) -> MarketSummaryResource<'_> {
        MarketSummaryResource::new(self)
    }

    /// Consumer Pulse: product attention and brand mentions as signals for
    /// public companies, without purchase recommendations.
    pub fn pulse(&self) -> Pulse<'_> {
        Pulse::new(self)
    }

    /// The ontology: tracked entities and entity search.
    pub fn ontology(&self) -> Ontology<'_> {
        Ontology::new(self)
    }

    /// Indexes: composite scalars tracked over time.
    pub fn indexes(&self) -> Indexes<'_> {
        Indexes::new(self)
    }

    /// Trackers: observational data products in one snapshot envelope.
    pub fn trackers(&self) -> Trackers<'_> {
        Trackers::new(self)
    }

    /// Calendars, including the earnings calendar.
    pub fn calendar(&self) -> Calendar<'_> {
        Calendar::new(self)
    }

    /// Earnings analysis, recent reporters, reactions, statistics and rankings.
    pub fn earnings(&self) -> Earnings<'_> {
        Earnings::new(self)
    }

    /// The stock and ETF screener.
    pub fn screener(&self) -> Screener<'_> {
        Screener::new(self)
    }

    /// Market-wide options intelligence.
    pub fn options(&self) -> Options<'_> {
        Options::new(self)
    }

    /// Check that the API answers and accepts this client's key, without returning an error.
    ///
    /// Sends one request, with no retries, to `GET /api/v1`, the API's key check, using this
    /// client's key, base URL, transport and timeout, and reports what happened:
    ///
    /// ```no_run
    /// # async fn run() -> sentisense::Result<()> {
    /// let client = sentisense::Client::from_env()?;
    /// let health = client.health().await;
    /// if !health.ok {
    ///     eprintln!("{:?}", health.error);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The call does not count toward the monthly allowance; the per-minute limit still
    /// applies.
    pub async fn health(&self) -> HealthStatus {
        const PATH: &str = "/api/v1";
        let started = tokio::time::Instant::now();
        let mut status = None;
        let result = match self.build_url(PATH, &[]) {
            Ok(url) => self
                .execute(HttpMethod::Get, &url, None, Some(0), &mut status)
                .await
                .and_then(|response| decode::<serde_json::Value>(PATH, &response)),
            Err(e) => Err(e),
        };
        let latency = started.elapsed();
        match result {
            Ok(_) => HealthStatus {
                ok: true,
                reachable: true,
                key_valid: Some(true),
                status,
                latency,
                error: None,
            },
            Err(error) => HealthStatus {
                ok: false,
                reachable: status.is_some(),
                key_valid: match (&error, status) {
                    (Error::Authentication { .. }, Some(_)) => Some(false),
                    _ => None,
                },
                status,
                latency,
                error: Some(error),
            },
        }
    }

    /// Drain up to 256 retained issues, oldest first. Clones share this queue.
    /// Draining leaves the cumulative eviction count unchanged.
    pub fn take_decode_issues(&self) -> Vec<crate::DecodeIssue> {
        self.inner
            .issues
            .lock()
            .unwrap()
            .retained
            .drain(..)
            .collect()
    }

    /// Total issues evicted since this client was built, across all clones.
    pub fn dropped_decode_issues(&self) -> u64 {
        self.inner.issues.lock().unwrap().dropped
    }

    fn decode_response<T: DeserializeOwned>(
        &self,
        path: &str,
        response: &HttpResponse,
    ) -> Result<T> {
        let (mut result, issues, first) = crate::de::capture(|| {
            let mut value = serde_json::from_slice(&response.body)?;
            crate::de::unify_ids(&mut value);
            crate::de::model::<T>(&value)
        });
        if let Some(message) = first {
            self.inner.issues.lock().unwrap().append(path, issues);
            if self.inner.strict {
                result = Err(serde::de::Error::custom(message));
            }
        }
        result.map_err(|source| Error::Decode {
            path: path.to_owned(),
            source,
        })
    }

    pub(crate) async fn get_list<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(String, String)],
    ) -> Result<Vec<T>> {
        self.get::<crate::de::ResponseList<T>>(path, query)
            .await
            .map(|list| list.0)
    }

    // ── internals ────────────────────────────────────────────────────

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(String, String)],
    ) -> Result<T> {
        let url = self.build_url(path, query)?;
        let response = self
            .execute(HttpMethod::Get, &url, None, None, &mut None)
            .await?;
        self.decode_response(path, &response)
    }

    pub(crate) async fn post<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let url = self.build_url(path, &[])?;
        let bytes = serde_json::to_vec(body).map_err(|e| {
            Error::InvalidRequest(format!("could not serialize the request body: {e}"))
        })?;
        let response = self
            .execute(HttpMethod::Post, &url, Some(bytes), None, &mut None)
            .await?;
        self.decode_response(path, &response)
    }

    /// Every endpoint lives under `/api/`. Anything else is refused here, before a request or
    /// the API key leaves the process.
    fn build_url(&self, path: &str, query: &[(String, String)]) -> Result<Url> {
        let refuse = || {
            let shown: String = path.chars().take(80).collect();
            Error::InvalidRequest(format!(
                "refusing to request {shown:?}: API paths start with /api/"
            ))
        };
        if !path.starts_with("/api/") {
            return Err(refuse());
        }
        let mut url = self.inner.base_url.join(path).map_err(|_| refuse())?;
        if !url.path().starts_with("/api/") || url.host_str() != self.inner.base_url.host_str() {
            return Err(refuse());
        }
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (k, v) in query {
                pairs.append_pair(k, v);
            }
        }
        Ok(url)
    }

    fn headers(&self, json_body: bool) -> Vec<(String, String)> {
        let mut headers = vec![("Accept".to_owned(), "application/json".to_owned())];
        if json_body {
            headers.push(("Content-Type".to_owned(), "application/json".to_owned()));
        }
        headers.push((API_KEY_HEADER.to_owned(), self.inner.api_key.clone()));
        headers.push(("User-Agent".to_owned(), self.inner.user_agent.clone()));
        headers
    }

    async fn send_once(
        &self,
        method: HttpMethod,
        url: &Url,
        body: Option<Vec<u8>>,
    ) -> std::result::Result<HttpResponse, NetworkFailure> {
        let request = HttpRequest {
            method,
            url: url.to_string(),
            headers: self.headers(body.is_some()),
            body,
        };
        match tokio::time::timeout(self.inner.timeout, self.inner.transport.send(request)).await {
            Err(_) => Err(NetworkFailure::TimedOut),
            Ok(Err(e)) => Err(NetworkFailure::Transport(e)),
            Ok(Ok(response)) => Ok(response),
        }
    }

    /// Send one request, retrying rate limits, server errors and network failures, and return
    /// the 2xx response. `max_retries` overrides the client's setting for this request;
    /// `last_status` receives the status of every response that arrives.
    async fn execute(
        &self,
        method: HttpMethod,
        url: &Url,
        body: Option<Vec<u8>>,
        max_retries: Option<u32>,
        last_status: &mut Option<u16>,
    ) -> Result<HttpResponse> {
        let max_retries = max_retries.unwrap_or(self.inner.max_retries);
        let mut delay: Option<Duration> = None;
        let mut attempt: u32 = 0;
        loop {
            if let Some(wait) = delay.take() {
                tokio::time::sleep(wait).await;
            }
            let response = match self.send_once(method, url, body.clone()).await {
                Ok(response) => response,
                Err(failure) => {
                    // No response arrived. Retry with the same backoff as a server error,
                    // unless the next attempt would fail the same way.
                    let retries = match &failure {
                        NetworkFailure::TimedOut => max_retries,
                        NetworkFailure::Transport(source) => {
                            network_retries(&**source, max_retries)
                        }
                    };
                    if attempt < retries {
                        delay = Some(backoff(attempt));
                        attempt += 1;
                        continue;
                    }
                    return Err(self.network_error(failure, url, attempt + 1));
                }
            };
            let status = response.status;
            *last_status = Some(status);

            // 202 means a deep chart range is still being built server-side. It is a 2xx, so
            // without this it would decode as an empty list: "no data" instead of "not ready
            // yet". Retry honouring Retry-After, then surface it.
            if method == HttpMethod::Get && status == 202 {
                let wait = retry_after_seconds(
                    response.header("Retry-After"),
                    DEEP_HISTORY_FALLBACK_WAIT_S,
                    MAX_DEEP_HISTORY_WAIT_S,
                );
                if attempt < max_retries {
                    delay = Some(Duration::from_secs_f64(wait));
                    attempt += 1;
                    continue;
                }
                return Err(Error::DeepHistoryUnavailable {
                    message: "Deep history is still being assembled. Retry in a few seconds."
                        .to_owned(),
                    retry_after: Duration::from_secs_f64(wait),
                });
            }

            if !(200..300).contains(&status) {
                // The monthly allowance is spent: no wait inside this process clears it.
                if status == 429 && allowance_exhausted(&response.body) {
                    return Err(self.error_from(&response));
                }
                let retryable = status == 429 || status >= 500;
                if retryable && attempt < max_retries {
                    if status == 429 || status == 503 {
                        // The server knows when it will have capacity and we do not, so its
                        // Retry-After beats any backoff of our own.
                        let requested = retry_after_seconds(
                            response.header("Retry-After"),
                            RATE_LIMIT_FALLBACK_WAIT_S,
                            f64::INFINITY,
                        );
                        if requested > MAX_RATE_LIMIT_WAIT_S {
                            // Retrying early would spend another request against a server
                            // that just said it is not ready. Hand the caller the figure. A
                            // 429 stays a RateLimit with its own code and the server's full
                            // wait, so a caller's rate-limit handling sees it.
                            if status == 429 {
                                return Err(self.error_from(&response));
                            }
                            let retry_after = saturating_duration(requested);
                            let body = ErrorBody::parse(&response.body);
                            return Err(Error::TemporarilyUnavailable {
                                status,
                                code: body.as_ref().and_then(|b| b.error.clone()),
                                message: format!(
                                    "Server asked for a {}s wait, longer than this client's {}s budget",
                                    retry_after.as_secs(),
                                    MAX_RATE_LIMIT_WAIT_S
                                ),
                                retry_after: Some(retry_after),
                                body: body.map(Box::new),
                            });
                        }
                        delay = Some(Duration::from_secs_f64(requested));
                    } else {
                        delay = Some(backoff(attempt));
                    }
                    attempt += 1;
                    continue;
                }
                return Err(self.error_from(&response));
            }

            return Ok(response);
        }
    }

    /// The error for a request that got no response after `attempts` tries.
    fn network_error(&self, failure: NetworkFailure, url: &Url, attempts: u32) -> Error {
        let host = match (url.host_str(), url.port()) {
            (Some(host), Some(port)) => format!("{host}:{port}"),
            (Some(host), None) => host.to_owned(),
            (None, _) => url.as_str().to_owned(),
        };
        let tries = if attempts > 1 {
            format!(" (gave up after {attempts} attempts)")
        } else {
            String::new()
        };
        match failure {
            NetworkFailure::TimedOut => Error::Network {
                code: "timeout".to_owned(),
                message: format!(
                    "Request to {host} timed out after {}ms{tries}",
                    self.inner.timeout.as_millis()
                ),
                source: None,
            },
            NetworkFailure::Transport(source) => {
                let error: &(dyn std::error::Error + 'static) = &*source;
                let code = network_code(error);
                let mut reason = network_reason(error);
                if reason.is_empty() {
                    reason = "the request failed".to_owned();
                }
                Error::Network {
                    code: code.to_owned(),
                    message: format!("Could not reach {host}: {reason}{tries}"),
                    source: Some(source),
                }
            }
        }
    }

    fn error_from(&self, response: &HttpResponse) -> Error {
        let status = response.status;
        let body = ErrorBody::parse(&response.body);
        let message = body
            .as_ref()
            .and_then(|b| b.message.clone())
            .or_else(|| {
                reqwest::StatusCode::from_u16(status)
                    .ok()
                    .and_then(|s| s.canonical_reason())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "API request failed".to_owned());
        let code = body.as_ref().and_then(|b| b.error.clone());
        let body = body.map(Box::new);
        match status {
            401 | 403 => Error::Authentication {
                status,
                code,
                message,
                body,
            },
            404 => Error::NotFound {
                code,
                message,
                body,
            },
            429 => Error::RateLimit {
                code,
                message,
                // The server's own figure, floored at 0.5 s but never capped: a caller running
                // its own backoff should wait as long as the server asked, not our budget.
                retry_after: server_retry_after(response),
                body,
            },
            // Reached when a 503 outlasts the retries, or at once with retries off.
            503 => Error::TemporarilyUnavailable {
                status,
                code,
                message,
                retry_after: server_retry_after(response),
                body,
            },
            _ => Error::Api {
                status,
                code,
                message,
                body,
            },
        }
    }
}

/// Why an attempt got no HTTP response.
enum NetworkFailure {
    /// The client's timeout expired.
    TimedOut,
    /// The transport returned an error.
    Transport(BoxError),
}

/// What [`Client::health`] found: whether the API answered and took the key.
#[derive(Debug)]
#[non_exhaustive]
pub struct HealthStatus {
    /// The API answered and accepted the key.
    pub ok: bool,
    /// An HTTP response arrived, whatever its status. `false` means the request never got one:
    /// see `error` for the reason (DNS, refused connection, proxy, TLS or timeout).
    pub reachable: bool,
    /// `Some(true)` when the API accepted the key, `Some(false)` when it refused it (401 or
    /// 403), and `None` when the response says nothing about the key: no response, a 429, or
    /// a server error.
    pub key_valid: Option<bool>,
    /// The HTTP status of the response, or `None` when none arrived.
    pub status: Option<u16>,
    /// Time from sending the request to the response or the failure.
    pub latency: Duration,
    /// The error the same request would have returned from any other method, such as an
    /// [`Error::Network`] or an [`Error::Authentication`]; `None` when `ok`.
    pub error: Option<Error>,
}

fn decode<T: DeserializeOwned>(path: &str, response: &HttpResponse) -> Result<T> {
    serde_json::from_slice(&response.body).map_err(|source| Error::Decode {
        path: path.to_owned(),
        source,
    })
}

/// Whether a 429 is an allowance rather than the per-minute limit. A body that is not JSON,
/// or has no error code, answers false and keeps the normal retry behaviour.
fn allowance_exhausted(body: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_owned))
        .is_some_and(|code| NON_RETRYABLE_429_CODES.contains(&code.as_str()))
}

/// A `Retry-After` header as seconds, clamped to `[0.5, max_wait]`, or `None` when it is
/// absent or not a finite number of seconds (an HTTP-date, say).
fn clamp_retry_after(raw: Option<&str>, max_wait: f64) -> Option<f64> {
    let raw = raw?.trim();
    if raw.is_empty() {
        return None;
    }
    let parsed: f64 = raw.parse().ok()?;
    if !parsed.is_finite() {
        return None;
    }
    Some(parsed.max(0.5).min(max_wait))
}

/// The response's `Retry-After` as the server sent it, floored at 0.5 s and not capped. A
/// number too large for a `Duration` saturates to `Duration::MAX` instead of panicking.
fn server_retry_after(response: &HttpResponse) -> Option<Duration> {
    clamp_retry_after(response.header("Retry-After"), f64::INFINITY).map(saturating_duration)
}

fn saturating_duration(seconds: f64) -> Duration {
    Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX)
}

/// The same clamp, falling back to `default` when the header gives nothing to go on.
fn retry_after_seconds(raw: Option<&str>, default: f64, max_wait: f64) -> f64 {
    clamp_retry_after(raw, max_wait).unwrap_or(default)
}

/// Exponential backoff with up to a second of jitter: 1 s, 2 s, 4 s ... capped at 60 s.
fn backoff(attempt: u32) -> Duration {
    let exp = BASE_DELAY_MS.saturating_mul(1u64 << attempt.min(16));
    let base = exp.min(MAX_DELAY_MS);
    let jitter = RandomState::new().build_hasher().finish() % 1_000;
    Duration::from_millis(base + jitter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_clamps_and_rejects_non_numbers() {
        assert_eq!(clamp_retry_after(Some("7"), 120.0), Some(7.0));
        assert_eq!(clamp_retry_after(Some("86400"), 120.0), Some(120.0));
        assert_eq!(clamp_retry_after(Some("0"), 120.0), Some(0.5));
        assert_eq!(clamp_retry_after(Some(" 2.5 "), 120.0), Some(2.5));
        assert_eq!(
            clamp_retry_after(Some("Wed, 21 Oct 2026 07:28:00 GMT"), 120.0),
            None
        );
        assert_eq!(clamp_retry_after(Some("inf"), 120.0), None);
        assert_eq!(clamp_retry_after(Some("NaN"), 120.0), None);
        assert_eq!(clamp_retry_after(Some(""), 120.0), None);
        assert_eq!(clamp_retry_after(None, 120.0), None);
        assert_eq!(retry_after_seconds(None, 3.0, 30.0), 3.0);
    }

    #[test]
    fn backoff_grows_and_caps_with_jitter_under_a_second() {
        for (attempt, base) in [
            (0u32, 1_000u64),
            (1, 2_000),
            (2, 4_000),
            (6, 60_000),
            (40, 60_000),
        ] {
            let d = backoff(attempt).as_millis() as u64;
            assert!(d >= base && d < base + 1_000, "attempt {attempt}: {d}ms");
        }
    }

    #[test]
    fn api_key_resolution() {
        assert_eq!(
            resolve_api_key(Some("k1"), Some("env".into())).as_deref(),
            Some("k1")
        );
        assert_eq!(
            resolve_api_key(Some(""), Some(" env ".into())).as_deref(),
            Some("env")
        );
        assert_eq!(
            resolve_api_key(Some("  k1\n"), Some("env".into())).as_deref(),
            Some("k1"),
            "a pasted key's surrounding whitespace and newline are trimmed"
        );
        assert_eq!(
            resolve_api_key(Some(" \t "), Some("env".into())).as_deref(),
            Some("env"),
            "a whitespace-only key falls back to the environment"
        );
        assert_eq!(
            resolve_api_key(None, Some("env".into())).as_deref(),
            Some("env")
        );
        assert_eq!(resolve_api_key(None, Some("   ".into())), None);
        assert_eq!(resolve_api_key(None, None), None);
    }

    #[test]
    fn user_agent_suffix_rules() {
        let v = env!("CARGO_PKG_VERSION");
        assert_eq!(user_agent(None), format!("sentisense-rust/{v}"));
        assert_eq!(user_agent(Some("   ")), format!("sentisense-rust/{v}"));
        assert_eq!(
            user_agent(Some("my-bot/1.4")),
            format!("sentisense-rust/{v} my-bot/1.4")
        );
        assert_eq!(
            user_agent(Some("a\r\nX-Evil: 1\nb")),
            format!("sentisense-rust/{v} a X-Evil: 1 b")
        );
    }
}
