//! ETF discovery, holdings and holdings-weighted aggregates.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Returned by `client.etfs().list()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfInfo {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `name` value.
    pub name: String,
    /// The API's `kbEntityId` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_entity_id: Option<String>,
    /// The API's `urlSlug` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// The API's `issuer` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    /// The API's `trackedIndex` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracked_index: Option<String>,
    /// The API's `assetClass` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<String>,
    /// Curated landscape card image for the fund, suitable for a list row or a
    /// profile header. Distinct from a square logo mark. Null when the fund has no
    /// curated image assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Quote snapshot for an ETF from `GET /api/v1/etfs/{ticker}/quote`: the same price-side
/// fields as the stock quote, with fund facts (AUM, expense ratio, NAV, inception date) in
/// place of market cap, P/E and EPS.
///
/// Every field except `ticker` and `timestamp` is left out of the response when unknown
/// rather than sent as `null`, so check for presence before rendering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfQuote {
    /// The API's `ticker` value.
    pub ticker: String,
    /// Regular-session price, delayed. During regular hours: the most recent regular-session value. Otherwise: the most recent regular-session close.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `change` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Change in percentage points: `-0.21` means -0.21%.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// Shares traded in the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    /// The API's `open` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<f64>,
    /// The API's `dayHigh` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_high: Option<f64>,
    /// The API's `dayLow` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_low: Option<f64>,
    /// The API's `previousClose` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_close: Option<f64>,
    /// The API's `week52High` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week52_high: Option<f64>,
    /// The API's `week52Low` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week52_low: Option<f64>,
    /// Trailing-12-month dividend yield as a fraction, not percentage points: `0.0099` is a
    /// 0.99% yield.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dividend_yield: Option<f64>,
    /// Assets under management, in USD. The fund analogue of a stock's market cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aum: Option<f64>,
    /// Annual expense ratio as a fraction: `0.0009` is 0.09%.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expense_ratio: Option<f64>,
    /// Net asset value per share, in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nav: Option<f64>,
    /// Fund inception date, ISO `"YYYY-MM-DD"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inception_date: Option<String>,
    /// Unix timestamp in MILLISECONDS of when this response was served. Not the age of the price.
    #[serde(deserialize_with = "crate::de::i64")]
    pub timestamp: i64,
    /// Unix timestamp in MILLISECONDS of the market data behind `currentPrice`. Read this for
    /// freshness rather than `timestamp`. Absent when the price cannot be dated, so treat an
    /// absent value as unknown age, not as fresh.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub price_as_of: Option<i64>,
    /// Pre-market or after-hours view. Absent during regular hours, overnight and weekends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_hours: Option<ExtendedHoursInfo>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EtfHoldings`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfHolding {
    /// The symbol as the issuer filed it. For an international fund this is the local exchange code, not a US ticker, so resolve stocks with `linkedTicker` instead.
    pub ticker: String,
    /// The API's `name` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Weight in the fund as a percentage (0-100).
    pub weight_pct: f64,
    /// ISO date "YYYY-MM-DD". First date this holding appeared in the composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen: Option<String>,
    /// Listing venue the issuer reported for this position, verbatim (e.g. "NYSE", "SIX Swiss Exchange"). Null when the source carries no venue column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange: Option<String>,
    /// The symbol as listed on `exchange`. Same value as `ticker`, named to make it clear the symbol is venue-local and may not identify a US company.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_ticker: Option<String>,
    /// The US stock symbol this holding resolves to, or null when it cannot be resolved to one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_ticker: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.etfs().holdings()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfHoldings {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `issuer` value.
    pub issuer: String,
    /// The API's `issuerEndpoint` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer_endpoint: Option<String>,
    /// ISO date "YYYY-MM-DD". Composition snapshot date from the issuer.
    pub as_of_date: String,
    /// Epoch seconds when SentiSense refreshed the composition.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub fetched_at: Option<i64>,
    /// ISO date "YYYY-MM-DD". When the composition is scheduled to be refreshed next.
    pub next_refresh_due: String,
    /// The API's `totalHoldings` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub total_holdings: i64,
    /// The API's `holdings` value.
    pub holdings: Vec<EtfHolding>,
    /// True when this is a top-N view rather than the full fund.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial: Option<bool>,
    /// Issuer's reported total holdings when `partial=true`.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub total_known_holdings: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EtfAnalystAggregate`], [`EtfInsiderAggregate`], [`EtfSentimentAggregate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfAggregateCoverage {
    /// The API's `holdingsCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub holdings_count: i64,
    /// The API's `holdingsCovered` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub holdings_covered: i64,
    /// Sum of weights (0-100) for the covered holdings.
    pub weight_covered: f64,
    /// The API's `partial` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial: Option<bool>,
    /// The API's `totalKnownHoldings` value.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub total_known_holdings: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EtfAnalystAggregate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WeightedConsensus {
    /// The API's `upsidePercent` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upside_percent: Option<f64>,
    /// The API's `consensusLabel` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consensus_label: Option<String>,
    /// Fractions of covered AUM in each bucket. Sums to ~1.0.
    pub distribution: std::collections::HashMap<String, f64>,
    /// The API's `totalAnalysts` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub total_analysts: i64,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EtfAnalystAggregate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfAnalystContributor {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `weightPct` value.
    pub weight_pct: f64,
    /// The API's `upsidePercent` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upside_percent: Option<f64>,
    /// The API's `consensusLabel` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consensus_label: Option<String>,
    /// Signed contribution to the fund's weighted upside in percentage points.
    pub contribution_pp: f64,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.etfs().analyst_aggregate()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfAnalystAggregate {
    /// The API's `ticker` value.
    pub ticker: String,
    /// ISO date "YYYY-MM-DD". Composition snapshot date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of_date: Option<String>,
    /// Epoch seconds when this rollup was computed.
    #[serde(deserialize_with = "crate::de::i64")]
    pub computed_at: i64,
    /// The API's `coverage` value.
    pub coverage: EtfAggregateCoverage,
    /// The API's `weightedConsensus` value.
    pub weighted_consensus: WeightedConsensus,
    /// Top contributors (up to 10) by absolute contribution to the weighted upside.
    pub top_contributors: Vec<EtfAnalystContributor>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EtfInsiderAggregate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WeightedNetFlow {
    /// Weighted net dollar flow (buys - sells). Negative = net selling.
    pub net_dollars: f64,
    /// The API's `buyDollars` value.
    pub buy_dollars: f64,
    /// The API's `sellDollars` value.
    pub sell_dollars: f64,
    /// Unweighted; for context.
    #[serde(deserialize_with = "crate::de::i64")]
    pub buy_trade_count: i64,
    /// Unweighted; for context.
    #[serde(deserialize_with = "crate::de::i64")]
    pub sell_trade_count: i64,
    /// The API's `distinctInsiderCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub distinct_insider_count: i64,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EtfInsiderAggregate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfInsiderContributor {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `weightPct` value.
    pub weight_pct: f64,
    /// Per-stock net flow over the window (signed).
    pub net_dollars: f64,
    /// Signed contribution to the weighted headline.
    pub weighted_net_dollars: f64,
    /// The API's `tradeCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub trade_count: i64,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.etfs().insider_aggregate()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfInsiderAggregate {
    /// The API's `ticker` value.
    pub ticker: String,
    /// ISO date "YYYY-MM-DD". Composition snapshot date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of_date: Option<String>,
    /// Epoch seconds when this rollup was computed.
    #[serde(deserialize_with = "crate::de::i64")]
    pub computed_at: i64,
    /// The API's `lookbackDays` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub lookback_days: i64,
    /// The API's `coverage` value.
    pub coverage: EtfAggregateCoverage,
    /// The API's `weightedNetFlow` value.
    pub weighted_net_flow: WeightedNetFlow,
    /// Top contributors (up to 10) by absolute weighted-net-dollar contribution.
    pub top_contributors: Vec<EtfInsiderContributor>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EtfSentimentAggregate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfSentimentReading {
    /// The API's `sentiSenseScore` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senti_sense_score: Option<f64>,
    /// BULLISH / NEUTRAL / BEARISH.
    pub score_label: String,
    /// Epoch seconds when the underlying metric was produced.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub as_of_timestamp: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.etfs().sentiment_aggregate()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfSentimentAggregate {
    /// The API's `ticker` value.
    pub ticker: String,
    /// ISO date "YYYY-MM-DD". Composition snapshot date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of_date: Option<String>,
    /// Epoch seconds when this aggregate was assembled.
    #[serde(deserialize_with = "crate::de::i64")]
    pub computed_at: i64,
    /// The API's `coverage` value.
    pub coverage: EtfAggregateCoverage,
    /// Holdings-weighted SentiSense across the fund's constituents.
    pub constituents_weighted: EtfSentimentReading,
    /// Direct reading from mentions of the fund's own ticker. Null for low-mention funds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct: Option<EtfSentimentReading>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.etfs().insider_aggregate()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetEtfInsiderAggregateOptions {
    /// Trailing window for the trade aggregation. Typical values: 30, 90. Default 30.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
}

impl GetEtfInsiderAggregateOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `lookbackDays`.
    pub fn lookback_days(mut self, value: impl Into<i64>) -> Self {
        self.lookback_days = Some(value.into());
        self
    }
}
