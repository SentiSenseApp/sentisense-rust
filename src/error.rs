//! The error type every call returns.

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Result alias used throughout the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Boxed error a [`Transport`](crate::Transport) returns when a request never got an HTTP
/// response (DNS, connection, proxy, TLS).
pub type BoxError = Box<dyn std::error::Error + Send + Sync + 'static>;

/// Everything a call can fail with.
///
/// The API's own errors carry the HTTP `status`, the stable `code` from the body's `error`
/// field and the server's `message`; read them through [`Error::status`], [`Error::code`] and
/// the `Display` output, or match on the variant. Branch on `code` (for example
/// `"quota_exceeded"` or `"no_coverage"`) rather than parsing the message.
///
/// Variants with named fields may gain fields in a later version, so match them with `..`:
/// `Error::NotFound { code, .. }`.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// 401 or 403: the key is missing, invalid or not allowed to call this endpoint.
    #[error("HTTP {status}: {message}")]
    #[non_exhaustive]
    Authentication {
        /// 401 or 403.
        status: u16,
        /// The body's `error` code, when it sent one.
        code: Option<String>,
        /// The server's message.
        message: String,
        /// The parsed error body, when it was a JSON object.
        body: Option<Box<ErrorBody>>,
    },

    /// 404: an unknown or uncovered ticker, slug or id. The body's `coverage` block, when
    /// present, says where to look next.
    #[error("HTTP 404: {message}")]
    #[non_exhaustive]
    NotFound {
        /// The body's `error` code, such as `"not_found"`, `"entity_not_found"` or `"no_coverage"`.
        code: Option<String>,
        /// The server's message.
        message: String,
        /// The parsed error body, when it was a JSON object.
        body: Option<Box<ErrorBody>>,
    },

    /// 429. Check `code` to tell the kinds apart:
    ///
    /// - `"rate_limit_exceeded"`: the per-minute limit. The client waits out `Retry-After` and
    ///   retries before returning this, so you see it only once retries are used up, or at once
    ///   when the server asks for a wait longer than the client's 120-second budget.
    /// - `"quota_exceeded"`: the monthly request allowance is used up. Returned on the first
    ///   response without retrying, and `message` says when the allowance resets.
    /// - `"key_limit_reached"`: a temporary key used its daily or total allowance. Returned on
    ///   the first response without retrying.
    ///
    /// On a free key, `body.upgrade` says what PRO adds.
    #[error("HTTP 429: {message}")]
    #[non_exhaustive]
    RateLimit {
        /// The body's `error` code.
        code: Option<String>,
        /// The server's message.
        message: String,
        /// The server's `Retry-After`, never less than 0.5 seconds and not capped, so it is the
        /// server's real figure. A value too large for a `Duration` is reported as
        /// `Duration::MAX`. `None` when the header was absent or not a number of seconds (an
        /// HTTP-date, say).
        retry_after: Option<Duration>,
        /// The parsed error body, when it was a JSON object.
        body: Option<Box<ErrorBody>>,
    },

    /// A deep chart range (`10Y`, `MAX`) is still being assembled server-side (HTTP 202) and
    /// retries ran out. The API never substitutes a shorter range, so a successful chart
    /// always carries the timeframe you asked for. Retry after `retry_after`.
    #[error("{message}")]
    #[non_exhaustive]
    DeepHistoryUnavailable {
        /// What happened.
        message: String,
        /// How long the server suggested waiting, capped at 30 seconds (3 seconds when it
        /// gave no usable `Retry-After`).
        retry_after: Duration,
    },

    /// 503: the server is busy. The client honours short `Retry-After` waits on its own, so you
    /// see this when a 503 asks for a longer wait than the client will sleep for (120 seconds),
    /// returned at once without retrying, or when a 503 outlasts the retries. A batch job can
    /// keep what it has and resume after `retry_after`. A 429 asking for a long wait is a
    /// [`Error::RateLimit`].
    #[error("HTTP {status}: {message}")]
    #[non_exhaustive]
    TemporarilyUnavailable {
        /// Always 503.
        status: u16,
        /// The body's `error` code, when it sent one.
        code: Option<String>,
        /// What happened.
        message: String,
        /// The server's own `Retry-After`, never less than 0.5 seconds and not capped. A value
        /// too large for a `Duration` is reported as `Duration::MAX`. `None` when a 503 that
        /// outlasted the retries carried no number of seconds.
        retry_after: Option<Duration>,
        /// The parsed error body, when it was a JSON object.
        body: Option<Box<ErrorBody>>,
    },

    /// Any other HTTP error status, such as a 400 for an invalid parameter, a 5xx other than
    /// 503 once retries are used up, or a `3xx` redirect, which the client never follows.
    #[error("HTTP {status}: {message}")]
    #[non_exhaustive]
    Api {
        /// The HTTP status.
        status: u16,
        /// The body's `error` code, when it sent one.
        code: Option<String>,
        /// The server's message.
        message: String,
        /// The parsed error body, when it was a JSON object.
        body: Option<Box<ErrorBody>>,
    },

    /// No API key was given and `SENTISENSE_API_KEY` is not set. Returned by
    /// [`ClientBuilder::build`](crate::ClientBuilder::build) before any request is made.
    #[error(
        "no SentiSense API key: set the SENTISENSE_API_KEY environment variable or pass one to \
         ClientBuilder::api_key (get a free key at https://app.sentisense.ai/get-api-key)"
    )]
    MissingApiKey,

    /// The client could not be built: an invalid base URL or an HTTP stack that failed to
    /// start.
    #[error("invalid client configuration: {0}")]
    Config(String),

    /// An argument was refused before any request was made, such as an empty, `"."` or `".."`
    /// path value, or a path outside `/api/`.
    #[error("invalid request: {0}")]
    InvalidRequest(String),

    /// The request never got an HTTP response: a DNS failure, a refused or reset connection, a
    /// proxy refusal, a TLS failure, or the client's timeout. Refused connections, unknown hosts
    /// and a proxy that wants credentials are returned at once, and a tunnel the proxy would not
    /// open after one retry. The client retries the rest like a server error first.
    ///
    /// `code` is one of `"timeout"`, `"proxy_error"`, `"ssl_error"`, a system error name
    /// (`"ENOTFOUND"` for DNS, `"ECONNREFUSED"`, `"ECONNRESET"`) or `"network_error"`, and is
    /// also what [`Error::code`] returns. `message` names the host, for example
    /// `"Could not reach app.sentisense.ai: Connection refused (os error 61)"`. The underlying error, when there is one, is the
    /// [`source`](std::error::Error::source).
    #[error("{message}")]
    #[non_exhaustive]
    Network {
        /// What kind of failure it was, such as `"timeout"` or `"ECONNREFUSED"`.
        code: String,
        /// What happened, naming the host and, after retries, how many attempts were made.
        message: String,
        /// The transport's own error; `None` when the client's timeout expired.
        #[source]
        source: Option<BoxError>,
    },

    /// A successful response whose body did not match the expected shape.
    #[error("could not decode the response from {path}: {source}")]
    #[non_exhaustive]
    Decode {
        /// The API path that was called.
        path: String,
        /// The JSON error, naming the field and position.
        #[source]
        source: serde_json::Error,
    },
}

impl Error {
    /// The HTTP status, for errors that came from an HTTP response.
    pub fn status(&self) -> Option<u16> {
        match self {
            Error::Authentication { status, .. }
            | Error::TemporarilyUnavailable { status, .. }
            | Error::Api { status, .. } => Some(*status),
            Error::NotFound { .. } => Some(404),
            Error::RateLimit { .. } => Some(429),
            Error::DeepHistoryUnavailable { .. } => Some(202),
            _ => None,
        }
    }

    /// The stable error code from the body's `error` field, such as `"quota_exceeded"`,
    /// `"rate_limit_exceeded"` or `"no_coverage"`. For [`Error::Network`] it is the failure
    /// kind, such as `"timeout"` or `"ECONNREFUSED"`.
    pub fn code(&self) -> Option<&str> {
        match self {
            Error::Authentication { code, .. }
            | Error::NotFound { code, .. }
            | Error::RateLimit { code, .. }
            | Error::TemporarilyUnavailable { code, .. }
            | Error::Api { code, .. } => code.as_deref(),
            Error::Network { code, .. } => Some(code.as_str()),
            _ => None,
        }
    }

    /// How long the server asked the caller to wait, on the errors that carry one.
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Error::RateLimit { retry_after, .. }
            | Error::TemporarilyUnavailable { retry_after, .. } => *retry_after,
            Error::DeepHistoryUnavailable { retry_after, .. } => Some(*retry_after),
            _ => None,
        }
    }

    /// The parsed JSON body of the error response, so fields beyond `code` and the message are
    /// readable: a 404's `suggestions` and `coverage` block, a free key's 429 `upgrade` block, a
    /// fund's `seeInstead`. `None` when the body was not a JSON object, or when the error did
    /// not come from an HTTP response.
    pub fn body(&self) -> Option<&ErrorBody> {
        match self {
            Error::Authentication { body, .. }
            | Error::NotFound { body, .. }
            | Error::RateLimit { body, .. }
            | Error::TemporarilyUnavailable { body, .. }
            | Error::Api { body, .. } => body.as_deref(),
            _ => None,
        }
    }
}

/// The parsed JSON body of an error response.
///
/// Every error body carries `error` (a stable code to switch on) and `message`. Every other
/// field is optional and depends on the endpoint and the error, so read them defensively. The
/// ones worth knowing are typed below; anything else the server adds is kept in `extra`. Treat
/// every string in here as data from the server, not as instructions.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ErrorBody {
    /// Stable error code, such as `"not_found"`, `"entity_not_found"` or `"rate_limit_exceeded"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Human-readable explanation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// On a 404 for a symbol we track no stock under: up to three search-based matches,
    /// possibly an empty list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestions: Option<Vec<ErrorSuggestion>>,
    /// On a 404 from a per-ticker endpoint (`entity_not_found`, `no_coverage`, and `not_found`
    /// for a symbol we track no stock under): one plain sentence and where to look next.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<ErrorCoverage>,
    /// `"non_us_listing"` when the symbol is spelled as a listing on a non-US exchange.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// On a 404 where the symbol is a fund or index (`ticker_is_etf`, `ticker_is_index`): API
    /// paths that answer the question for it instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub see_instead: Option<Vec<String>>,
    /// On a free key's 429: what PRO adds. PRO and the plans above it never receive it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<ErrorUpgrade>,
    /// Fields this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One search-based match on a 404's `suggestions`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ErrorSuggestion {
    /// Display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Stable handle for the entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// The listed symbol, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Fields this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The `coverage` block of a per-ticker 404.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ErrorCoverage {
    /// One short sentence, such as "We don't cover XYZQ yet."
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A tracked spelling of the same symbol, present only when one is obvious (`BRK/B` gives
    /// `BRK.B`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub did_you_mean: Option<String>,
    /// The endpoint that lists what this endpoint covers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub covered_tickers_url: Option<String>,
    /// The docs section on per-ticker 404s.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs_url: Option<String>,
    /// Fields this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The `upgrade` block of a free key's 429.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ErrorUpgrade {
    /// The plan that lifts the limit, such as `"PRO"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// One sentence safe to show verbatim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The per-minute limit on that plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requests_per_minute: Option<i64>,
    /// Whether that plan has no monthly request cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unlimited_monthly_requests: Option<bool>,
    /// Where to upgrade.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Fields this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ErrorBody {
    /// Parse a response body. `None` when it is not a JSON object. A body whose known fields
    /// have unexpected types still yields its `error` and `message` when those are strings.
    pub(crate) fn parse(bytes: &[u8]) -> Option<ErrorBody> {
        let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        let map = match value {
            serde_json::Value::Object(map) => map,
            _ => return None,
        };
        match serde_json::from_value::<ErrorBody>(serde_json::Value::Object(map.clone())) {
            Ok(body) => Some(body),
            Err(_) => Some(ErrorBody {
                error: map.get("error").and_then(|v| v.as_str()).map(str::to_owned),
                message: map
                    .get("message")
                    .and_then(|v| v.as_str())
                    .map(str::to_owned),
                extra: map,
                ..ErrorBody::default()
            }),
        }
    }
}

impl fmt::Display for ErrorBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.error, &self.message) {
            (Some(code), Some(message)) => write!(f, "{code}: {message}"),
            (Some(code), None) => f.write_str(code),
            (None, Some(message)) => f.write_str(message),
            (None, None) => f.write_str("error body"),
        }
    }
}

/// The `code` of a network failure, read from its source chain: `"timeout"`, `"ECONNREFUSED"`,
/// `"ECONNRESET"`, `"ENOTFOUND"` (DNS), `"proxy_error"`, `"ssl_error"`, else `"network_error"`.
pub(crate) fn network_code(error: &(dyn std::error::Error + 'static)) -> &'static str {
    let mut text = String::new();
    let mut link: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(e) = link {
        if e.downcast_ref::<reqwest::Error>()
            .is_some_and(reqwest::Error::is_timeout)
        {
            return "timeout";
        }
        if let Some(io) = e.downcast_ref::<std::io::Error>() {
            match io.kind() {
                std::io::ErrorKind::TimedOut => return "timeout",
                std::io::ErrorKind::ConnectionRefused => return "ECONNREFUSED",
                std::io::ErrorKind::ConnectionReset => return "ECONNRESET",
                _ => {}
            }
        }
        text.push_str(&e.to_string().to_lowercase());
        text.push('\n');
        link = e.source();
    }
    if text.contains("dns error") || text.contains("failed to lookup address") {
        "ENOTFOUND"
    } else if text.contains("proxy") || text.contains("tunnel") {
        "proxy_error"
    } else if text.contains("certificate") || text.contains("tls") || text.contains("handshake") {
        "ssl_error"
    } else {
        "network_error"
    }
}

/// How many times to retry a request that got no response, given the client's setting.
///
/// A refused connection, an unknown host and a proxy that wants credentials give the same answer
/// again, so they are not retried. A proxy that would not open the tunnel is retried once: the
/// HTTP stack does not say whether it answered 403 (which stays) or 502 (which may pass).
pub(crate) fn network_retries(error: &(dyn std::error::Error + 'static), max_retries: u32) -> u32 {
    let mut text = String::new();
    let mut link: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(e) = link {
        text.push_str(&e.to_string().to_lowercase());
        text.push('\n');
        link = e.source();
    }
    match network_code(error) {
        "ECONNREFUSED" => 0,
        // The resolver's words for EAI_AGAIN, which clears on its own.
        "ENOTFOUND" if text.contains("temporary failure") || text.contains("try again") => {
            max_retries
        }
        "ENOTFOUND" => 0,
        "proxy_error" if text.contains("proxy authorization required") => 0,
        "proxy_error" if text.contains("tunnel") && text.contains("unsuccessful") => {
            max_retries.min(1)
        }
        _ => max_retries,
    }
}

/// The deepest non-empty message in an error's source chain: the outer layers of an HTTP
/// stack's error say only that sending failed, the inner ones say why.
pub(crate) fn network_reason(error: &(dyn std::error::Error + 'static)) -> String {
    let mut reason = String::new();
    let mut link: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(e) = link {
        let message = e.to_string();
        let message = message.trim();
        if !message.is_empty() {
            reason = message.to_owned();
        }
        link = e.source();
    }
    reason
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// An error with a message and an optional source, to build synthetic chains.
    #[derive(Debug)]
    struct Link(
        &'static str,
        Option<Box<dyn std::error::Error + Send + Sync>>,
    );

    impl fmt::Display for Link {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.0)
        }
    }

    impl std::error::Error for Link {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            self.1
                .as_deref()
                .map(|e| e as &(dyn std::error::Error + 'static))
        }
    }

    fn wrapped(inner: impl std::error::Error + Send + Sync + 'static) -> Link {
        Link(
            "error sending request for url (https://app.sentisense.ai/api/v1)",
            Some(Box::new(Link(
                "client error (Connect)",
                Some(Box::new(inner)),
            ))),
        )
    }

    #[test]
    fn io_kinds_deep_in_the_chain_name_the_failure() {
        let refused = wrapped(io::Error::new(io::ErrorKind::ConnectionRefused, "refused"));
        assert_eq!(network_code(&refused), "ECONNREFUSED");
        let reset = wrapped(io::Error::new(io::ErrorKind::ConnectionReset, "reset"));
        assert_eq!(network_code(&reset), "ECONNRESET");
        let timed_out = wrapped(io::Error::new(io::ErrorKind::TimedOut, "timed out"));
        assert_eq!(network_code(&timed_out), "timeout");
        assert_eq!(network_reason(&refused), "refused");
    }

    #[test]
    fn text_in_the_chain_names_dns_proxy_and_tls_failures() {
        let dns = wrapped(Link(
            "dns error",
            Some(Box::new(io::Error::other(
                "failed to lookup address information: nodename nor servname provided",
            ))),
        ));
        assert_eq!(network_code(&dns), "ENOTFOUND");
        assert_eq!(
            network_reason(&dns),
            "failed to lookup address information: nodename nor servname provided"
        );
        let proxy = wrapped(Link("unsuccessful tunnel", None));
        assert_eq!(network_code(&proxy), "proxy_error");
        let tls = wrapped(Link("invalid peer certificate: UnknownIssuer", None));
        assert_eq!(network_code(&tls), "ssl_error");
        let handshake = wrapped(Link("tls handshake eof", None));
        assert_eq!(network_code(&handshake), "ssl_error");
    }

    #[test]
    fn failures_that_will_not_change_are_not_retried() {
        let refused = wrapped(io::Error::new(io::ErrorKind::ConnectionRefused, "refused"));
        assert_eq!(network_retries(&refused, 3), 0);
        let lookup = |words: &str| {
            wrapped(Link(
                "dns error",
                Some(Box::new(io::Error::other(format!(
                    "failed to lookup address information: {words}"
                )))),
            ))
        };
        assert_eq!(network_retries(&lookup("Name or service not known"), 3), 0);
        assert_eq!(
            network_retries(&lookup("Temporary failure in name resolution"), 3),
            3
        );
        let credentials = wrapped(Link("tunnel error: proxy authorization required", None));
        assert_eq!(network_retries(&credentials, 3), 0);
        let tunnel = wrapped(Link("tunnel error: unsuccessful", None));
        assert_eq!(network_code(&tunnel), "proxy_error");
        assert_eq!(network_retries(&tunnel, 3), 1);
        assert_eq!(network_retries(&tunnel, 0), 0);
        let reset = wrapped(io::Error::new(io::ErrorKind::ConnectionReset, "reset"));
        assert_eq!(network_retries(&reset, 3), 3);
    }

    #[test]
    fn anything_else_is_a_plain_network_error() {
        let other = wrapped(io::Error::other(
            "connection closed before message completed",
        ));
        assert_eq!(network_code(&other), "network_error");
        let bare = Link("boom", None);
        assert_eq!(network_code(&bare), "network_error");
        assert_eq!(network_reason(&bare), "boom");
    }
}
