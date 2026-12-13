//! Wall Street analyst coverage, consensus, actions and estimates.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Returned by `client.analyst().consensus()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystConsensus {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `currentPrice` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `targetLow` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_low: Option<f64>,
    /// The API's `targetMean` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_mean: Option<f64>,
    /// The API's `targetHigh` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_high: Option<f64>,
    /// The API's `targetMedian` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_median: Option<f64>,
    /// The API's `numberOfAnalysts` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub number_of_analysts: i64,
    /// The API's `upsidePercent` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upside_percent: Option<f64>,
    /// The API's `consensusLabel` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consensus_label: Option<String>,
    /// The API's `recommendationMean` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation_mean: Option<f64>,
    /// PRO-only; zero in the free preview.
    #[serde(deserialize_with = "crate::de::i64")]
    pub strong_buy: i64,
    /// PRO-only; zero in the free preview.
    #[serde(deserialize_with = "crate::de::i64")]
    pub buy: i64,
    /// PRO-only; zero in the free preview.
    #[serde(deserialize_with = "crate::de::i64")]
    pub hold: i64,
    /// PRO-only; zero in the free preview.
    #[serde(deserialize_with = "crate::de::i64")]
    pub sell: i64,
    /// PRO-only; zero in the free preview.
    #[serde(deserialize_with = "crate::de::i64")]
    pub strong_sell: i64,
    /// The API's `updatedAt` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// As-of instant of the row in epoch seconds. Returned on every tier, free preview included.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_at_epoch: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One daily observation of the analyst consensus, as observed on `snapshotDate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystConsensusHistoryPoint {
    /// Market-calendar date of the observation, `"YYYY-MM-DD"`.
    pub snapshot_date: String,
    /// UTC observation instant, formatted as ISO-8601 with whole seconds.
    pub observed_at: String,
    /// UTC observation instant in epoch seconds.
    #[serde(deserialize_with = "crate::de::i64")]
    pub observed_at_epoch: i64,
    /// Deprecated: always an empty string; do not read it. Kept so existing code keeps
    /// working, and will be removed in a future release.
    pub source: String,
    /// `false` when the vendor panel did not come back that day and the distribution
    /// counts are carried forward.
    pub counts_observed: bool,
    /// The API's `currentPrice` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `targetLow` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_low: Option<f64>,
    /// The API's `targetMean` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_mean: Option<f64>,
    /// `null` in a free preview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_median: Option<f64>,
    /// The API's `targetHigh` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_high: Option<f64>,
    /// The API's `numberOfAnalysts` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub number_of_analysts: i64,
    /// The API's `upsidePercent` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upside_percent: Option<f64>,
    /// `null` in a free preview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation_mean: Option<f64>,
    /// `null` in a free preview.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub strong_buy: Option<i64>,
    /// `null` in a free preview.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub buy: Option<i64>,
    /// `null` in a free preview.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub hold: Option<i64>,
    /// `null` in a free preview.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub sell: Option<i64>,
    /// `null` in a free preview.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub strong_sell: Option<i64>,
    /// The API's `consensusLabel` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consensus_label: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.analyst().consensus_history()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystConsensusHistory {
    /// The API's `ticker` value.
    pub ticker: String,
    /// Inclusive first date of the served window, `"YYYY-MM-DD"`.
    pub from: String,
    /// Inclusive last date of the served window, `"YYYY-MM-DD"`.
    pub to: String,
    /// Rows returned after the limit and any free-preview clipping.
    #[serde(deserialize_with = "crate::de::i64")]
    pub count: i64,
    /// Daily observations ordered by `snapshotDate` ascending.
    pub history: Vec<AnalystConsensusHistoryPoint>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One recorded call associated with a stock move.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystCalledItCall {
    /// The API's `firm` value.
    pub firm: String,
    /// Always present; `null` when the publisher named nobody.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst_name: Option<String>,
    ///
    /// Known values: `"firm"`, `"analyst"`.
    pub attribution: String,
    /// The API's `priceTarget` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_target: Option<f64>,
    /// The API's `priorPriceTarget` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_price_target: Option<f64>,
    /// Publication date, `"YYYY-MM-DD"`.
    pub published_on: String,
    /// The API's `daysBeforeMove` value.
    pub days_before_move: f64,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Factual call history as recorded when a stock moved 20% or more over five sessions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystCalledItMove {
    /// The API's `insightId` value.
    pub insight_id: String,
    /// When the observation was generated, in epoch seconds.
    #[serde(deserialize_with = "crate::de::i64")]
    pub generated_at: i64,
    /// First session date, `"YYYY-MM-DD"`.
    pub move_start_date: String,
    /// Last session date, `"YYYY-MM-DD"`.
    pub move_end_date: String,
    /// The API's `movePct` value.
    pub move_pct: f64,
    /// The API's `moveWindowSessions` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub move_window_sessions: i64,
    /// The API's `lookbackDays` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub lookback_days: i64,
    /// Move-level counts remain intact in a free preview.
    #[serde(deserialize_with = "crate::de::i64")]
    pub covering_firms: i64,
    /// The API's `revisedWithMove` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub revised_with_move: i64,
    /// The API's `revisedAgainstMove` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub revised_against_move: i64,
    /// The API's `leftUnchanged` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub left_unchanged: i64,
    /// PRO: all recorded calls. FREE: up to five on the newest move.
    pub calls: Vec<AnalystCalledItCall>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.analyst().called_it()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetAnalystCalledItOptions {
    /// Maximum moves, newest first. Default 10; minimum 1, maximum 50.
    /// The API rejects values below 1 and clamps values above 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetAnalystCalledItOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Returned by `client.analyst().actions()`, `client.analyst().market_activity()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystAction {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `actionDate` value.
    pub action_date: String,
    /// The API's `firm` value.
    pub firm: String,
    /// UPGRADE, DOWNGRADE, INITIATE, REITERATE, OTHER
    pub action_type: String,
    /// The API's `fromGrade` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_grade: Option<String>,
    /// The API's `toGrade` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_grade: Option<String>,
    /// The price target the firm stated with this action, raw as stated on the day. `null`
    /// when the firm stated none or the row is not covered, never zero. PRO (and sample
    /// companies): every free preview row carries `null`. On `client.analyst().actions()`, rows
    /// dated before a split of the ticker carry `null`, because firms do not restate old
    /// targets. Absent on older responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_target: Option<f64>,
    /// The target the firm moved from, as stated with this action; read the pair as
    /// "400 to 200". `null` when we hold none, when the firm kept its target unchanged, and
    /// always when `priceTarget` is `null`. Same PRO and split rules as `priceTarget`.
    /// Absent on older responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_price_target: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Consensus EPS estimate for one forward period.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystEstimate {
    /// Period label as sent by the API: usually a date such as `"2026-10-29"` for the
    /// current quarter (a relative code such as `"0q"` when no date is known yet), a
    /// relative code such as `"+1q"`, `"0y"` or `"+1y"` otherwise. Use
    /// `periodType` to tell periods apart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_label: Option<String>,
    ///
    /// Known values: `"CURRENT_QUARTER"`, `"NEXT_QUARTER"`, `"CURRENT_YEAR"`, `"NEXT_YEAR"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Last day of the fiscal period the row estimates, ISO `"YYYY-MM-DD"`, in the company's
    /// own fiscal calendar. `null` when not known. Absent on older responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period_end: Option<String>,
    /// Fiscal quarter the row estimates, in the company's own fiscal calendar, such as
    /// `"Q3 2026"`: the same label as `fiscalQuarter` on the earnings calendar. Quarter rows
    /// only: `null` on the year rows, and `null` when the quarter is not established. Absent
    /// on older responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_quarter: Option<String>,
    /// Month and year in which the estimated quarter ends, such as `"Jan 2027"`, read from the
    /// row's fiscal period end. A quarter that closes in the first days of a month (a 52/53-week
    /// year) names that month. Quarter rows only: `null` on the year rows, and `null` when not
    /// established. Absent on older responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_period: Option<String>,
    /// Lowest analyst EPS estimate for the period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_low: Option<f64>,
    /// Mean analyst EPS estimate for the period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_mean: Option<f64>,
    /// Highest analyst EPS estimate for the period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_high: Option<f64>,
    /// Analysts contributing to the estimate.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub number_of_analysts: Option<i64>,
    /// Lowest analyst revenue estimate for the period, in US dollars (absolute, not millions).
    /// `null` when the row carries no revenue estimate, which includes every company that does
    /// not report in US dollars. Absent on older responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_low: Option<f64>,
    /// Mean analyst revenue estimate, in US dollars. Same `null` rule as `revenueLow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_mean: Option<f64>,
    /// Highest analyst revenue estimate, in US dollars. Same `null` rule as `revenueLow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_high: Option<f64>,
    /// Analysts contributing a revenue estimate, counted separately from `numberOfAnalysts`.
    /// Same `null` rule as `revenueLow`.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub number_of_analysts_revenue: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Reported EPS against the consensus estimate for one past report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystEarningsSurprise {
    /// Period label as sent by the API, e.g. `"2026-07-30"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_label: Option<String>,
    /// ISO date `"YYYY-MM-DD"` the results were reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Consensus EPS estimate going into the report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_eps: Option<f64>,
    /// Reported EPS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_eps: Option<f64>,
    /// As sent by the API: a fraction rounded to 2 decimals (0.07 = 7%), despite the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surprise_percent: Option<f64>,
    /// Signed true percent: (actualEps - estimateEps) * 100 / abs(estimateEps),
    /// rounded half-up to 2 decimals. Null when either EPS is missing or the estimate
    /// is zero. The legacy surprisePercent fraction is unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surprise_pct: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.analyst().estimates()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystEstimatesResponse {
    /// The listing the per-share figures are quoted for. Estimates are stored under a
    /// company's primary share class, so `BRK-A` answers `"BRK.B"` and `GOOG` answers
    /// `"GOOGL"`. Absent on older responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The API's `estimates` value.
    pub estimates: Vec<AnalystEstimate>,
    /// The API's `surprises` value.
    pub surprises: Vec<AnalystEarningsSurprise>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.analyst().actions()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetAnalystActionsOptions {
    /// Days of history to return. Default 90.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
}

impl GetAnalystActionsOptions {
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

/// Options for `client.analyst().consensus_history()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetAnalystConsensusHistoryOptions {
    /// First snapshot date, inclusive, as `"YYYY-MM-DD"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Last snapshot date, inclusive, as `"YYYY-MM-DD"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Maximum rows to return, 1 to 366. Omitted, the API uses 90.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetAnalystConsensusHistoryOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `from`.
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// Sets `to`.
    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.analyst().market_activity()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetAnalystMarketActivityOptions {
    /// Days of history to return. Default 30.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
}

impl GetAnalystMarketActivityOptions {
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

/// A named analyst, as referenced from a note.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystRef {
    /// Addresses `analyst().profile(slug)` and `analyst().calls(slug)`. `null` when we hold no
    /// profile for the named analyst; the `name` is still returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// The API's `name` value.
    pub name: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One price target note.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystNote {
    /// ISO date the note was published, `"YYYY-MM-DD"`.
    pub published_date: String,
    /// The individual named on the note, or `null` when the report named nobody.
    /// Absent means the report did not identify one, never that the note did not happen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst: Option<AnalystRef>,
    /// The API's `priceTarget` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_target: Option<f64>,
    /// The API's `adjPriceTarget` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adj_price_target: Option<f64>,
    /// The API's `priceWhenPosted` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_when_posted: Option<f64>,
    /// The API's `newsTitle` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_title: Option<String>,
    /// The API's `newsUrl` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_url: Option<String>,
    /// The API's `newsPublisher` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_publisher: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A firm's most recent rating action. Published at firm level, with no individual attached.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystFirmRating {
    /// The API's `rating` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<String>,
    /// The API's `priorRating` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_rating: Option<String>,
    /// UPGRADE, DOWNGRADE, INITIATE, REITERATE, OTHER
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,
    /// ISO date of the action, `"YYYY-MM-DD"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A named analyst on a firm's desk, as it appears on a coverage row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystCoverageAnalyst {
    /// Addresses `analyst().profile(slug)` and `analyst().calls(slug)`. `null` for a named
    /// analyst we hold no profile for; the row keeps the `name` rather than being dropped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// The API's `name` value.
    pub name: String,
    /// The API's `noteCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub note_count: i64,
    /// The API's `firstNote` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_note: Option<String>,
    /// The API's `lastNote` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_note: Option<String>,
    /// The API's `latestPriceTarget` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_price_target: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One firm covering the ticker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystCoverageFirm {
    /// The API's `firm` value.
    pub firm: String,
    /// Individuals we can name on this desk. Possibly empty: not every note names one.
    pub analysts: Vec<AnalystCoverageAnalyst>,
    /// This firm's price target notes in the window. `0` on a rating-only firm.
    #[serde(deserialize_with = "crate::de::i64")]
    pub note_count: i64,
    /// The API's `attributedNoteCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub attributed_note_count: i64,
    /// The API's `unattributedNoteCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub unattributed_note_count: i64,
    /// ISO dates bounding this firm's notes. `null` on a rating-only firm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_note: Option<String>,
    /// The API's `lastNote` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_note: Option<String>,
    /// The firm's most recent note. `null` on a rating-only firm, so read `noteCount` first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_note: Option<AnalystNote>,
    /// The API's `firmRating` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firm_rating: Option<AnalystFirmRating>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Covering firms counted by the tier of their current rating. Counted over the whole
/// book before the free truncation, so `buy + hold + sell + unrated === total` and a free
/// key reads the same numbers as a PRO one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystRatingBuckets {
    /// Buy-tier grades: Buy, Overweight, Outperform, Strong Buy, Sector Outperform.
    #[serde(deserialize_with = "crate::de::i64")]
    pub buy: i64,
    /// Hold-tier grades: Hold, Neutral, Equal-Weight, Market Perform.
    #[serde(deserialize_with = "crate::de::i64")]
    pub hold: i64,
    /// Sell-tier grades.
    #[serde(deserialize_with = "crate::de::i64")]
    pub sell: i64,
    /// No current rating on record (a price-target-only desk), or a grade we do not recognise.
    #[serde(deserialize_with = "crate::de::i64")]
    pub unrated: i64,
    /// Every covering firm. Equals `firmCount`.
    #[serde(deserialize_with = "crate::de::i64")]
    pub total: i64,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.analyst().coverage()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystCoverage {
    /// The API's `ticker` value.
    pub ticker: String,
    /// Window actually applied after clamping, in days.
    #[serde(deserialize_with = "crate::de::i64")]
    pub window_days: i64,
    /// ISO date the response was built.
    pub as_of: String,
    /// Firms with at least one note **or** one rating action in the window.
    #[serde(deserialize_with = "crate::de::i64")]
    pub firm_count: i64,
    /// How many of `firmCount` appear on a rating action alone. Firms that published a
    /// target are `firmCount - ratingOnlyFirmCount`.
    #[serde(deserialize_with = "crate::de::i64")]
    pub rating_only_firm_count: i64,
    /// The same firms split by the tier of their current rating. A different population from
    /// `strongBuy`..`strongSell` on the consensus endpoint, which report the provider's
    /// analyst survey rather than the firms in this book, so do not reconcile the two.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating_buckets: Option<AnalystRatingBuckets>,
    /// The API's `namedAnalystCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub named_analyst_count: i64,
    /// The API's `noteCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub note_count: i64,
    /// Notes that name an individual.
    #[serde(deserialize_with = "crate::de::i64")]
    pub attributed_note_count: i64,
    /// Notes that name no individual.
    #[serde(deserialize_with = "crate::de::i64")]
    pub unattributed_note_count: i64,
    /// Plain-language statement of what an absent name means.
    pub attribution_note: String,
    /// Firm rows, most recently active first. PRO: all. FREE: 5.
    pub coverage: Vec<AnalystCoverageFirm>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One firm an analyst has published under.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystFirmTenure {
    /// The API's `firm` value.
    pub firm: String,
    /// ISO date of the earliest note we hold from this analyst at this firm.
    pub first_seen: String,
    /// ISO date of the most recent one.
    pub last_seen: String,
    /// The API's `mostRecent` value.
    pub most_recent: bool,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One ticker in an analyst's coverage book.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystCoverageBookEntry {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `noteCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub note_count: i64,
    /// The API's `firstNote` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_note: Option<String>,
    /// The API's `lastNote` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_note: Option<String>,
    /// The API's `latestPriceTarget` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_price_target: Option<f64>,
    /// The API's `latestFirm` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_firm: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.analyst().profile()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystProfile {
    /// The API's `slug` value.
    pub slug: String,
    /// The API's `name` value.
    pub name: String,
    /// `"sell_side_equity"`
    pub role: String,
    /// Where this analyst last published, which is not necessarily where they work today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_firm: Option<String>,
    /// The API's `firms` value.
    pub firms: Vec<AnalystFirmTenure>,
    /// The API's `firstSeen` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen: Option<String>,
    /// The API's `lastSeen` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
    /// Price target notes attributed to this analyst.
    #[serde(deserialize_with = "crate::de::i64")]
    pub note_count: i64,
    /// Distinct tickers covered.
    #[serde(deserialize_with = "crate::de::i64")]
    pub ticker_count: i64,
    /// PRO: the full book. FREE: the 5 most recently covered tickers.
    pub coverage: Vec<AnalystCoverageBookEntry>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One row of an analyst's call history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystCall {
    /// ISO date the note was published, `"YYYY-MM-DD"`. Day granularity on purpose.
    pub published_date: String,
    /// The API's `ticker` value.
    pub ticker: String,
    /// The firm this analyst published under at the time.
    pub firm: String,
    /// The API's `priceTarget` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_target: Option<f64>,
    /// The API's `adjPriceTarget` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adj_price_target: Option<f64>,
    /// The API's `priceWhenPosted` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_when_posted: Option<f64>,
    /// The API's `newsTitle` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_title: Option<String>,
    /// The API's `newsUrl` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_url: Option<String>,
    /// The API's `newsPublisher` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_publisher: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.analyst().coverage()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetAnalystCoverageOptions {
    /// Coverage window in days, 1 to 1825. Omitted, the API applies its own default of
    /// 365. Values above the cap are clamped rather than rejected, and `data.windowDays`
    /// reports the window actually applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
}

impl GetAnalystCoverageOptions {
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

/// Options for `client.analyst().calls()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetAnalystCallsOptions {
    /// Page size, 1 to 200. Omitted, the API applies its own default of 25.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Rows to skip. Omitted, the API starts at 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl GetAnalystCallsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `offset`.
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }
}
