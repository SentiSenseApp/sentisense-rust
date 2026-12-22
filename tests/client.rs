//! Client behaviour: headers, configuration, error mapping, retries, deep-history waits and
//! timeouts. Timing tests run on tokio's paused clock, so a 60-second wait takes no real time
//! and the elapsed virtual time is exact.

mod common;

use std::time::Duration;

use common::{client, client_with, try_client_with, FakeTransport, TEST_KEY};
use sentisense::types::GetChartOptions;
use sentisense::{Client, Error};
use tokio::time::Instant;

const OK: &str = r#"{"ticker":"AAPL","currentPrice":1.0,"change":0,"changePercent":0,"previousClose":1,"volume":10,"timestamp":1700000000000}"#;

// ── headers and configuration ──

#[tokio::test]
async fn sends_key_accept_and_user_agent() {
    let fake = FakeTransport::new();
    fake.json(200, OK);
    let c = client(&fake);
    c.stocks().price("AAPL").await.unwrap();
    let req = fake.last();
    assert_eq!(req.header("X-SentiSense-API-Key"), Some(TEST_KEY));
    assert_eq!(req.header("Accept"), Some("application/json"));
    assert_eq!(req.header("Content-Type"), None);
    assert_eq!(
        req.header("User-Agent"),
        Some(format!("sentisense-rust/{}", env!("CARGO_PKG_VERSION")).as_str())
    );
}

#[test]
fn user_agent_has_the_shape_the_server_recognizes() {
    // The server's usage telemetry matches `sentisense-(python|node|go|java|ruby|rust|php|dotnet)/<version>`.
    let ua = format!("sentisense-rust/{}", env!("CARGO_PKG_VERSION"));
    assert_eq!(ua, "sentisense-rust/1.0.0");
    let version = ua.strip_prefix("sentisense-rust/").unwrap();
    let parts: Vec<&str> = version.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert!(parts
        .iter()
        .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())));
}

#[tokio::test]
async fn appends_the_user_agent_suffix_on_get_and_post() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client_with(&fake, |b| b.user_agent_suffix("my-bot/1.4"));
    let _ = c.stocks().price("AAPL").await;
    assert_eq!(
        fake.last().header("User-Agent"),
        Some("sentisense-rust/1.0.0 my-bot/1.4")
    );
    let plan = sentisense::types::ScreenerPlan::new(vec![]);
    let _ = c
        .screener()
        .run(&sentisense::types::ScreenerExecuteOptions::new(plan))
        .await;
    let post = fake.last();
    assert_eq!(
        post.header("User-Agent"),
        Some("sentisense-rust/1.0.0 my-bot/1.4")
    );
    assert_eq!(post.header("X-SentiSense-API-Key"), Some(TEST_KEY));
}

#[tokio::test]
async fn ignores_an_empty_suffix_and_collapses_line_breaks() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client_with(&fake, |b| b.user_agent_suffix("   "));
    let _ = c.stocks().price("AAPL").await;
    assert_eq!(
        fake.last().header("User-Agent"),
        Some("sentisense-rust/1.0.0")
    );

    let c = client_with(&fake, |b| b.user_agent_suffix("bot\r\nX-Injected: yes"));
    let _ = c.stocks().price("AAPL").await;
    assert_eq!(
        fake.last().header("User-Agent"),
        Some("sentisense-rust/1.0.0 bot X-Injected: yes")
    );
}

#[tokio::test]
async fn uses_a_custom_base_url() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client_with(&fake, |b| b.base_url("http://localhost:8080/"));
    let _ = c.stocks().quote("AAPL").await;
    assert_eq!(
        fake.last().url,
        "http://localhost:8080/api/v1/stocks/AAPL/quote"
    );
    let _ = c.stocks().price("BRK.B").await;
    assert_eq!(
        fake.last().url,
        "http://localhost:8080/api/v1/stocks/price?ticker=BRK.B"
    );
}

#[test]
fn refuses_an_invalid_base_url() {
    let fake = FakeTransport::new();
    for bad in ["not a url", "ftp://example.com", "mailto:x@example.com"] {
        let err = try_client_with(&fake, |b| b.api_key("k").base_url(bad)).unwrap_err();
        assert!(matches!(err, Error::Config(_)), "{bad}: {err:?}");
    }
}

/// Environment-variable cases run in one test, since tests share the process environment.
#[tokio::test]
async fn api_key_from_the_environment_or_fail_fast() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");

    std::env::remove_var("SENTISENSE_API_KEY");
    let err = try_client_with(&fake, |b| b).unwrap_err();
    assert!(matches!(err, Error::MissingApiKey));
    let message = err.to_string();
    assert!(message.contains("SENTISENSE_API_KEY"), "{message}");
    assert!(
        message.contains("https://app.sentisense.ai/get-api-key"),
        "{message}"
    );
    let err = try_client_with(&fake, |b| b.api_key("")).unwrap_err();
    assert!(matches!(err, Error::MissingApiKey));
    assert_eq!(fake.count(), 0, "nothing is sent without a key");

    std::env::set_var("SENTISENSE_API_KEY", "  env_key  ");
    let c = try_client_with(&fake, |b| b).unwrap();
    let _ = c.stocks().price("AAPL").await;
    assert_eq!(fake.last().header("X-SentiSense-API-Key"), Some("env_key"));

    let c = try_client_with(&fake, |b| b.api_key("explicit")).unwrap();
    let _ = c.stocks().price("AAPL").await;
    assert_eq!(fake.last().header("X-SentiSense-API-Key"), Some("explicit"));
    std::env::remove_var("SENTISENSE_API_KEY");
}

#[test]
fn debug_output_never_shows_the_key() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    let shown = format!("{c:?}");
    assert!(!shown.contains(TEST_KEY), "{shown}");
    assert!(shown.contains("redacted"));
}

#[test]
fn client_and_futures_are_send() {
    fn assert_send<T: Send>(_: &T) {}
    fn assert_send_sync<T: Send + Sync + Clone + 'static>() {}
    assert_send_sync::<Client>();
    let fake = FakeTransport::new();
    let c = client(&fake);
    let fut = c.stocks().quote("AAPL");
    assert_send(&fut);
    let fut = c.stocks().prices(&["AAPL"]);
    assert_send(&fut);
}

// ── error mapping ──

#[tokio::test]
async fn maps_401_and_403_to_authentication() {
    for status in [401u16, 403] {
        let fake = FakeTransport::new();
        fake.json(
            status,
            r#"{"error":"invalid_api_key","message":"Invalid API key"}"#,
        );
        let err = client(&fake).stocks().quote("AAPL").await.unwrap_err();
        match &err {
            Error::Authentication {
                status: s,
                code,
                message,
                ..
            } => {
                assert_eq!(*s, status);
                assert_eq!(code.as_deref(), Some("invalid_api_key"));
                assert_eq!(message, "Invalid API key");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(err.status(), Some(status));
    }
}

#[tokio::test]
async fn maps_404_and_keeps_the_coverage_body() {
    let fake = FakeTransport::new();
    fake.json(
        404,
        r#"{"error":"not_found","message":"No stock for BRK/B","suggestions":[{"name":"Berkshire Hathaway","urlSlug":"Berkshire-Hathaway","ticker":"BRK.B"}],
            "coverage":{"message":"We don't cover BRK/B yet.","didYouMean":"BRK.B","coveredTickersUrl":"/api/v1/stocks","docsUrl":"https://sentisense.ai/docs/"},"newThing":1}"#,
    );
    let err = client(&fake).stocks().quote("BRK/B").await.unwrap_err();
    assert!(matches!(err, Error::NotFound { .. }));
    assert_eq!(err.status(), Some(404));
    assert_eq!(err.code(), Some("not_found"));
    assert_eq!(err.to_string(), "HTTP 404: No stock for BRK/B");
    let body = err.body().unwrap();
    assert_eq!(
        body.coverage.as_ref().unwrap().did_you_mean.as_deref(),
        Some("BRK.B")
    );
    assert_eq!(
        body.suggestions.as_ref().unwrap()[0].ticker.as_deref(),
        Some("BRK.B")
    );
    assert_eq!(body.extra["newThing"], 1);
}

#[tokio::test]
async fn maps_other_statuses_to_api_error() {
    let fake = FakeTransport::new();
    fake.json(
        400,
        r#"{"error":"invalid_session","message":"session must be a past trading day"}"#,
    );
    let err = client(&fake).stocks().quote("AAPL").await.unwrap_err();
    match &err {
        Error::Api { status, code, .. } => {
            assert_eq!(*status, 400);
            assert_eq!(code.as_deref(), Some("invalid_session"));
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn an_error_body_that_is_not_json_gives_the_reason_phrase() {
    let fake = FakeTransport::new();
    fake.respond(
        502,
        &[("Content-Type", "text/html")],
        "<html>bad gateway</html>",
    );
    let err = client(&fake).stocks().quote("AAPL").await.unwrap_err();
    assert!(matches!(err, Error::Api { status: 502, .. }));
    assert_eq!(err.to_string(), "HTTP 502: Bad Gateway");
    assert!(err.body().is_none());
    assert!(err.code().is_none());
}

#[tokio::test]
async fn a_free_keys_429_keeps_its_upgrade_block() {
    let fake = FakeTransport::new();
    fake.respond(
        429,
        &[("Retry-After", "30")],
        r#"{"error":"rate_limit_exceeded","message":"Slow down","upgrade":{"plan":"PRO","requestsPerMinute":300,"unlimitedMonthlyRequests":true,"url":"https://sentisense.ai/pricing"}}"#,
    );
    let err = client(&fake).stocks().quote("AAPL").await.unwrap_err();
    let upgrade = err.body().unwrap().upgrade.as_ref().unwrap();
    assert_eq!(upgrade.plan.as_deref(), Some("PRO"));
    assert_eq!(upgrade.requests_per_minute, Some(300));
    assert_eq!(err.retry_after(), Some(Duration::from_secs(30)));
}

#[tokio::test]
async fn rate_limit_retry_after_is_the_servers_figure_or_absent() {
    let cases: [(Option<&str>, Option<Duration>); 5] = [
        (Some("7"), Some(Duration::from_secs(7))),
        (Some("86400"), Some(Duration::from_secs(86400))),
        (Some("0"), Some(Duration::from_millis(500))),
        (Some("Wed, 21 Oct 2026 07:28:00 GMT"), None),
        (None, None),
    ];
    for (header, want) in cases {
        let fake = FakeTransport::new();
        let headers: Vec<(&str, &str)> = header.map(|h| ("Retry-After", h)).into_iter().collect();
        fake.respond(
            429,
            &headers,
            r#"{"error":"rate_limit_exceeded","message":"Slow down"}"#,
        );
        let err = client(&fake).stocks().quote("AAPL").await.unwrap_err();
        assert!(matches!(err, Error::RateLimit { .. }));
        assert_eq!(err.retry_after(), want, "Retry-After {header:?}");
    }
}

#[tokio::test]
async fn a_redirect_is_returned_as_an_error_and_not_retried() {
    let fake = FakeTransport::new();
    fake.respond(
        302,
        &[(
            "Location",
            "https://elsewhere.example/api/v1/stocks/AAPL/quote",
        )],
        "",
    );
    let c = client_with(&fake, |b| b.max_retries(3));
    let err = c.stocks().quote("AAPL").await.unwrap_err();
    assert!(matches!(err, Error::Api { status: 302, .. }), "{err:?}");
    assert_eq!(fake.count(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_network_failure_is_retried_then_succeeds() {
    let fake = FakeTransport::new();
    fake.fail("connection refused").json(200, OK);
    let c = client_with(&fake, |b| b.max_retries(3));
    let start = Instant::now();
    let quote = c.stocks().quote("AAPL").await.unwrap();
    assert_eq!(quote.ticker, "AAPL");
    assert_eq!(fake.count(), 2);
    let waited = start.elapsed();
    assert!(
        waited >= Duration::from_secs(1) && waited < Duration::from_secs(2),
        "backoff like a server error: {waited:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn network_failures_exhaust_to_a_network_error() {
    let fake = FakeTransport::new();
    for _ in 0..4 {
        fake.fail("tunnel refused by the proxy");
    }
    let c = client_with(&fake, |b| b.max_retries(3));
    let err = c.stocks().quote("AAPL").await.unwrap_err();
    assert_eq!(fake.count(), 4);
    match &err {
        Error::Network {
            code,
            message,
            source,
            ..
        } => {
            assert_eq!(code, "proxy_error");
            assert_eq!(
                message,
                "Could not reach app.sentisense.ai: tunnel refused by the proxy (gave up after 4 attempts)"
            );
            assert!(source.is_some());
        }
        other => panic!("expected Error::Network, got {other:?}"),
    }
    assert_eq!(err.code(), Some("proxy_error"));
    assert_eq!(err.status(), None);
    assert!(std::error::Error::source(&err).is_some());
}

#[tokio::test]
async fn a_single_network_failure_names_the_host_without_an_attempt_count() {
    let fake = FakeTransport::new();
    let c = client_with(&fake, |b| {
        b.base_url("http://127.0.0.1:8080").max_retries(0)
    });
    fake.fail("connection closed before message completed");
    let err = c.stocks().quote("AAPL").await.unwrap_err();
    assert_eq!(err.code(), Some("network_error"));
    assert_eq!(
        err.to_string(),
        "Could not reach 127.0.0.1:8080: connection closed before message completed"
    );
}

#[tokio::test]
async fn a_request_the_client_refuses_to_build_is_not_a_network_error() {
    let fake = FakeTransport::new();
    let c = client_with(&fake, |b| b.max_retries(3));
    let err = c.stocks().quote("..").await.unwrap_err();
    assert!(matches!(err, Error::InvalidRequest(_)), "{err:?}");
    assert_eq!(fake.count(), 0);
}

#[tokio::test]
async fn a_body_of_the_wrong_shape_is_a_decode_error_naming_the_path() {
    let fake = FakeTransport::new();
    fake.json(200, r#"["unexpected"]"#);
    let err = client(&fake).stocks().quote("AAPL").await.unwrap_err();
    match &err {
        Error::Decode { path, .. } => assert_eq!(path, "/api/v1/stocks/AAPL/quote"),
        other => panic!("{other:?}"),
    }
    assert!(err.to_string().contains("StockQuote"), "{err}");
    // An object with none of the fields decodes to an empty model and says so.
    fake.json(200, r#"{"unexpected":true}"#);
    let c = client(&fake);
    assert_eq!(c.stocks().quote("AAPL").await.unwrap().current_price, None);
    assert_eq!(c.take_decode_issues().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn times_out() {
    let fake = FakeTransport::new();
    fake.hang();
    let c = client_with(&fake, |b| b.timeout(Duration::from_secs(5)).max_retries(0));
    let start = Instant::now();
    let err = c.stocks().quote("AAPL").await.unwrap_err();
    match &err {
        Error::Network { code, message, .. } => {
            assert_eq!(code, "timeout");
            assert_eq!(
                message,
                "Request to app.sentisense.ai timed out after 5000ms"
            );
        }
        other => panic!("expected Error::Network, got {other:?}"),
    }
    assert_eq!(err.code(), Some("timeout"));
    assert_eq!(start.elapsed(), Duration::from_secs(5));
    assert_eq!(fake.count(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_timeout_is_retried_and_counts_the_attempts() {
    let fake = FakeTransport::new();
    fake.hang().hang();
    let c = client_with(&fake, |b| b.timeout(Duration::from_secs(5)).max_retries(1));
    let err = c.stocks().quote("AAPL").await.unwrap_err();
    assert_eq!(err.code(), Some("timeout"));
    assert_eq!(
        err.to_string(),
        "Request to app.sentisense.ai timed out after 5000ms (gave up after 2 attempts)"
    );
    assert_eq!(fake.count(), 2);

    fake.hang().json(200, OK);
    let quote = c.stocks().quote("AAPL").await.unwrap();
    assert_eq!(quote.ticker, "AAPL");
}

// ── retries ──

#[tokio::test(start_paused = true)]
async fn waits_out_a_per_minute_429_then_succeeds() {
    let fake = FakeTransport::new();
    fake.respond(
        429,
        &[("Retry-After", "2")],
        r#"{"error":"rate_limit_exceeded","message":"Slow down"}"#,
    )
    .json(200, OK);
    let c = client_with(&fake, |b| b.max_retries(3));
    let start = Instant::now();
    let price = c.stocks().price("AAPL").await.unwrap();
    assert_eq!(price.ticker, "AAPL");
    assert_eq!(start.elapsed(), Duration::from_secs(2));
    assert_eq!(fake.count(), 2);
}

#[tokio::test(start_paused = true)]
async fn returns_the_429_once_retries_are_used_up() {
    let fake = FakeTransport::new();
    for _ in 0..3 {
        fake.respond(
            429,
            &[("Retry-After", "1")],
            r#"{"error":"rate_limit_exceeded","message":"Slow down"}"#,
        );
    }
    let c = client_with(&fake, |b| b.max_retries(2));
    let err = c.stocks().price("AAPL").await.unwrap_err();
    assert_eq!(err.code(), Some("rate_limit_exceeded"));
    assert_eq!(fake.count(), 3);
}

#[tokio::test(start_paused = true)]
async fn never_retries_quota_exceeded_even_with_retry_after() {
    let fake = FakeTransport::new();
    fake.respond(
        429,
        &[("Retry-After", "5")],
        r#"{"error":"quota_exceeded","message":"Monthly allowance used. Resets on December 1."}"#,
    );
    let c = client_with(&fake, |b| b.max_retries(3));
    let start = Instant::now();
    let err = c.stocks().price("AAPL").await.unwrap_err();
    assert!(matches!(err, Error::RateLimit { .. }));
    assert_eq!(err.code(), Some("quota_exceeded"));
    assert!(err.to_string().contains("Resets on December 1"));
    assert!(err.body().is_some());
    assert_eq!(fake.count(), 1);
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn never_retries_a_temporary_keys_limit() {
    let fake = FakeTransport::new();
    fake.json(
        429,
        r#"{"error":"key_limit_reached","message":"Daily limit reached"}"#,
    );
    let c = client_with(&fake, |b| b.max_retries(3));
    let err = c.stocks().price("AAPL").await.unwrap_err();
    assert_eq!(err.code(), Some("key_limit_reached"));
    assert_eq!(fake.count(), 1);
}

#[tokio::test(start_paused = true)]
async fn keeps_retrying_a_429_whose_body_is_not_json() {
    let fake = FakeTransport::new();
    fake.respond(429, &[("Retry-After", "1")], "Too Many Requests")
        .json(200, OK);
    let c = client_with(&fake, |b| b.max_retries(1));
    c.stocks().price("AAPL").await.unwrap();
    assert_eq!(fake.count(), 2);
}

#[tokio::test(start_paused = true)]
async fn backs_off_exponentially_with_jitter_on_5xx() {
    let fake = FakeTransport::new();
    fake.json(500, r#"{"error":"internal","message":"boom"}"#)
        .json(502, "{}")
        .json(200, OK);
    let c = client_with(&fake, |b| b.max_retries(3));
    let start = Instant::now();
    c.stocks().price("AAPL").await.unwrap();
    let elapsed = start.elapsed();
    // 1 s + jitter, then 2 s + jitter, jitter under a second each time.
    assert!(
        elapsed >= Duration::from_secs(3) && elapsed < Duration::from_secs(5),
        "{elapsed:?}"
    );
    assert_eq!(fake.count(), 3);
}

#[tokio::test(start_paused = true)]
async fn returns_the_5xx_once_retries_are_used_up() {
    let fake = FakeTransport::new();
    fake.always(500, r#"{"error":"internal","message":"boom"}"#);
    let c = client_with(&fake, |b| b.max_retries(2));
    let err = c.stocks().price("AAPL").await.unwrap_err();
    assert!(matches!(err, Error::Api { status: 500, .. }));
    assert_eq!(fake.count(), 3);
}

#[tokio::test(start_paused = true)]
async fn max_retries_zero_returns_at_once() {
    let fake = FakeTransport::new();
    fake.always(503, r#"{"message":"busy"}"#);
    let c = client(&fake);
    let start = Instant::now();
    let err = c.stocks().price("AAPL").await.unwrap_err();
    assert!(
        matches!(
            err,
            Error::TemporarilyUnavailable {
                status: 503,
                retry_after: None,
                ..
            }
        ),
        "{err:?}"
    );
    assert_eq!(err.to_string(), "HTTP 503: busy");
    assert_eq!(fake.count(), 1);
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn waits_exactly_as_long_as_a_503_asks() {
    let fake = FakeTransport::new();
    fake.respond(
        503,
        &[("Retry-After", "7")],
        r#"{"message":"Temporarily unavailable"}"#,
    )
    .json(200, OK);
    let c = client_with(&fake, |b| b.max_retries(1));
    let start = Instant::now();
    c.stocks().price("AAPL").await.unwrap();
    assert_eq!(start.elapsed(), Duration::from_secs(7));
    assert_eq!(fake.count(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_503_without_retry_after_waits_the_sixty_second_fallback() {
    let fake = FakeTransport::new();
    fake.json(503, r#"{"message":"busy"}"#).json(200, OK);
    let c = client_with(&fake, |b| b.max_retries(1));
    let start = Instant::now();
    c.stocks().price("AAPL").await.unwrap();
    assert_eq!(start.elapsed(), Duration::from_secs(60));
}

#[tokio::test(start_paused = true)]
async fn hands_back_a_wait_longer_than_the_budget() {
    let fake = FakeTransport::new();
    fake.respond(
        503,
        &[("Retry-After", "600")],
        r#"{"error":"busy","message":"Temporarily unavailable"}"#,
    );
    let c = client_with(&fake, |b| b.max_retries(1));
    let start = Instant::now();
    let err = c.stocks().price("AAPL").await.unwrap_err();
    match &err {
        Error::TemporarilyUnavailable {
            status,
            retry_after,
            body,
            ..
        } => {
            assert_eq!(*status, 503);
            assert_eq!(*retry_after, Some(Duration::from_secs(600)), "unclamped");
            assert_eq!(
                body.as_ref().unwrap().message.as_deref(),
                Some("Temporarily unavailable")
            );
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(err.code(), Some("busy"));
    assert_eq!(fake.count(), 1);
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn a_long_429_is_a_rate_limit_with_the_servers_full_wait() {
    for retries in [0u32, 3] {
        let fake = FakeTransport::new();
        fake.respond(
            429,
            &[("Retry-After", "900")],
            r#"{"error":"rate_limit_exceeded","message":"Slow down"}"#,
        );
        let c = client_with(&fake, |b| b.max_retries(retries));
        let start = Instant::now();
        let err = c.stocks().price("AAPL").await.unwrap_err();
        assert!(
            matches!(err, Error::RateLimit { .. }),
            "retries {retries}: {err:?}"
        );
        assert_eq!(err.status(), Some(429));
        assert_eq!(err.code(), Some("rate_limit_exceeded"));
        assert_eq!(
            err.retry_after(),
            Some(Duration::from_secs(900)),
            "retries {retries}: the server's figure, not the client's budget"
        );
        assert_eq!(fake.count(), 1, "retries {retries}: not retried");
        assert_eq!(start.elapsed(), Duration::ZERO);
    }
}

#[tokio::test(start_paused = true)]
async fn a_503_that_outlasts_the_retries_is_temporarily_unavailable() {
    let fake = FakeTransport::new();
    for _ in 0..3 {
        fake.respond(
            503,
            &[("Retry-After", "1")],
            r#"{"error":"busy","message":"Temporarily unavailable"}"#,
        );
    }
    let c = client_with(&fake, |b| b.max_retries(2));
    let start = Instant::now();
    let err = c.stocks().price("AAPL").await.unwrap_err();
    match &err {
        Error::TemporarilyUnavailable {
            status,
            code,
            retry_after,
            ..
        } => {
            assert_eq!(*status, 503);
            assert_eq!(code.as_deref(), Some("busy"));
            assert_eq!(*retry_after, Some(Duration::from_secs(1)));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(fake.count(), 3);
    assert_eq!(start.elapsed(), Duration::from_secs(2));

    // Without a usable Retry-After the client waits its fallback, and the error says it has
    // no figure from the server rather than inventing one.
    let fake = FakeTransport::new();
    fake.always(503, r#"{"message":"busy"}"#);
    let c = client_with(&fake, |b| b.max_retries(1));
    let err = c.stocks().price("AAPL").await.unwrap_err();
    assert!(
        matches!(
            err,
            Error::TemporarilyUnavailable {
                status: 503,
                retry_after: None,
                ..
            }
        ),
        "{err:?}"
    );
    assert_eq!(fake.count(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_retry_after_too_large_for_a_duration_is_an_error_not_a_panic() {
    for (status, header) in [
        (503u16, "100000000000000000000"),
        (429, "100000000000000000000"),
        (503, "1e300"),
    ] {
        let fake = FakeTransport::new();
        fake.respond(
            status,
            &[("Retry-After", header)],
            r#"{"error":"busy","message":"Temporarily unavailable"}"#,
        );
        let c = client_with(&fake, |b| b.max_retries(1));
        let err = c.stocks().price("AAPL").await.unwrap_err();
        match (status, &err) {
            (503, Error::TemporarilyUnavailable { .. }) | (429, Error::RateLimit { .. }) => {}
            (_, other) => panic!("{status} {header}: {other:?}"),
        }
        assert_eq!(err.status(), Some(status));
        assert_eq!(
            err.retry_after(),
            Some(Duration::MAX),
            "Retry-After {header}"
        );
        assert_eq!(fake.count(), 1);
    }
}

const SCREENER_OK: &str = r#"{"results":[],"matched":0,"limit":100}"#;

fn empty_screen() -> sentisense::types::ScreenerExecuteOptions {
    sentisense::types::ScreenerExecuteOptions::new(sentisense::types::ScreenerPlan::new(vec![]))
}

#[tokio::test(start_paused = true)]
async fn post_retries_a_503_then_succeeds() {
    let fake = FakeTransport::new();
    fake.respond(503, &[("Retry-After", "2")], r#"{"message":"busy"}"#)
        .json(200, SCREENER_OK);
    let c = client_with(&fake, |b| b.max_retries(3));
    let start = Instant::now();
    let result = c.screener().run(&empty_screen()).await.unwrap();
    assert_eq!(result.matched, Some(0));
    assert_eq!(fake.count(), 2);
    assert_eq!(start.elapsed(), Duration::from_secs(2));
    let requests = fake.requests();
    assert_eq!(
        requests[0].body, requests[1].body,
        "the retry sends the same body"
    );
    assert!(requests[1].body.is_some());
}

#[tokio::test(start_paused = true)]
async fn post_retries_500s_and_network_failures_then_returns_the_last_error() {
    let fake = FakeTransport::new();
    fake.json(500, r#"{"message":"boom"}"#)
        .fail("connection reset")
        .json(500, r#"{"message":"boom"}"#);
    let c = client_with(&fake, |b| b.max_retries(2));
    let err = c.screener().run_etfs(&empty_screen()).await.unwrap_err();
    assert!(matches!(err, Error::Api { status: 500, .. }), "{err:?}");
    assert_eq!(fake.count(), 3);
}

#[tokio::test]
async fn post_never_retries_quota_exceeded() {
    let fake = FakeTransport::new();
    fake.json(
        429,
        r#"{"error":"quota_exceeded","message":"Monthly allowance used"}"#,
    );
    let c = client_with(&fake, |b| b.max_retries(3));
    let err = c.screener().run(&empty_screen()).await.unwrap_err();
    assert_eq!(err.code(), Some("quota_exceeded"));
    assert_eq!(fake.count(), 1);
}

// ── 202: deep history still building ──

#[tokio::test(start_paused = true)]
async fn waits_for_deep_history_then_returns_the_chart() {
    let fake = FakeTransport::new();
    fake.respond(202, &[("Retry-After", "2")], "")
        .json(200, r#"[{"timestamp":1700000000000,"date":"2023-11-14","open":1,"high":1,"low":1,"close":1,"volume":1}]"#);
    let c = client_with(&fake, |b| b.max_retries(3));
    let start = Instant::now();
    let chart = c
        .stocks()
        .chart("AAPL", GetChartOptions::new().timeframe("MAX"))
        .await
        .unwrap();
    assert_eq!(chart.timeframe.unwrap(), "MAX");
    assert_eq!(chart.data.len(), 1);
    assert_eq!(start.elapsed(), Duration::from_secs(2));
    assert_eq!(fake.count(), 2);
}

#[tokio::test(start_paused = true)]
async fn deep_history_unavailable_once_retries_run_out() {
    let fake = FakeTransport::new();
    fake.respond(202, &[("Retry-After", "4")], "")
        .respond(202, &[("Retry-After", "4")], "");
    let c = client_with(&fake, |b| b.max_retries(1));
    let err = c
        .stocks()
        .chart("AAPL", GetChartOptions::new().timeframe("10Y"))
        .await
        .unwrap_err();
    assert!(
        matches!(err, Error::DeepHistoryUnavailable { .. }),
        "{err:?}"
    );
    assert_eq!(err.retry_after(), Some(Duration::from_secs(4)));
    assert_eq!(err.status(), Some(202));
    assert_eq!(fake.count(), 2);
}

#[tokio::test]
async fn caps_an_oversized_deep_history_wait_and_falls_back_on_a_date() {
    for (header, want) in [
        ("86400", Duration::from_secs(30)),
        ("Wed, 21 Oct 2026 07:28:00 GMT", Duration::from_secs(3)),
    ] {
        let fake = FakeTransport::new();
        fake.respond(202, &[("Retry-After", header)], "");
        let err = client(&fake)
            .stocks()
            .chart("AAPL", GetChartOptions::new().timeframe("MAX"))
            .await
            .unwrap_err();
        assert_eq!(err.retry_after(), Some(want), "{header}");
    }
}

// ── health ──

#[tokio::test]
async fn health_ok_on_a_2xx() {
    let fake = FakeTransport::new();
    fake.json(200, r#"{"status":"ok"}"#);
    let c = client_with(&fake, |b| b.max_retries(3));
    let h = c.health().await;
    assert!(h.ok && h.reachable);
    assert_eq!(h.key_valid, Some(true));
    assert_eq!(h.status, Some(200));
    assert!(h.error.is_none());
    let req = fake.last();
    assert_eq!(req.method.as_str(), "GET");
    assert_eq!(req.url, "https://app.sentisense.ai/api/v1");
    assert_eq!(req.header("X-SentiSense-API-Key"), Some(TEST_KEY));
    assert_eq!(fake.count(), 1);
}

#[tokio::test]
async fn health_reports_a_refused_key() {
    let fake = FakeTransport::new();
    fake.json(
        401,
        r#"{"error":"invalid_api_key","message":"Invalid API key"}"#,
    );
    let h = client_with(&fake, |b| b.max_retries(3)).health().await;
    assert!(!h.ok && h.reachable);
    assert_eq!(h.key_valid, Some(false));
    assert_eq!(h.status, Some(401));
    assert!(matches!(h.error, Some(Error::Authentication { .. })));
    assert_eq!(fake.count(), 1);
}

#[tokio::test]
async fn health_never_retries_a_429_or_a_5xx() {
    for (status, body) in [
        (
            429u16,
            r#"{"error":"rate_limit_exceeded","message":"slow down"}"#,
        ),
        (500, r#"{"message":"boom"}"#),
        (503, r#"{"message":"busy"}"#),
    ] {
        let fake = FakeTransport::new();
        fake.respond(status, &[("Retry-After", "1")], body);
        let h = client_with(&fake, |b| b.max_retries(3)).health().await;
        assert!(!h.ok && h.reachable, "{status}");
        assert_eq!(h.key_valid, None, "{status}");
        assert_eq!(h.status, Some(status));
        assert_eq!(h.error.as_ref().and_then(Error::status), Some(status));
        assert_eq!(fake.count(), 1, "{status}: exactly one request");
    }
}

#[tokio::test]
async fn health_reports_an_unreachable_api() {
    let fake = FakeTransport::new();
    fake.fail("dns error: failed to lookup address information");
    let h = client_with(&fake, |b| b.max_retries(3)).health().await;
    assert!(!h.ok && !h.reachable);
    assert_eq!(h.key_valid, None);
    assert_eq!(h.status, None);
    match &h.error {
        Some(Error::Network { code, message, .. }) => {
            assert_eq!(code, "ENOTFOUND");
            assert!(
                message.starts_with("Could not reach app.sentisense.ai: "),
                "{message}"
            );
            assert!(!message.contains("attempts"), "{message}");
        }
        other => panic!("expected Error::Network, got {other:?}"),
    }
    assert_eq!(fake.count(), 1);
}

#[tokio::test]
async fn health_is_not_ok_when_a_2xx_body_is_not_json() {
    let fake = FakeTransport::new();
    fake.respond(200, &[("Content-Type", "text/html")], "<html></html>");
    let h = client(&fake).health().await;
    assert!(!h.ok && h.reachable);
    assert_eq!(h.status, Some(200));
    assert_eq!(h.key_valid, None);
    assert!(matches!(h.error, Some(Error::Decode { .. })));
}
