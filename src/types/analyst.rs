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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The company the ticker resolved to. `null` when no name is on record.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The API's `currentPrice` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `targetLow` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_low: Option<f64>,
    /// The API's `targetMean` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_mean: Option<f64>,
    /// The API's `targetHigh` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_high: Option<f64>,
    /// The API's `targetMedian` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_median: Option<f64>,
    /// The API's `numberOfAnalysts` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_analysts: Option<i64>,
    /// The API's `upsidePercent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upside_percent: Option<f64>,
    /// The API's `consensusLabel` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consensus_label: Option<String>,
    /// The API's `recommendationMean` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation_mean: Option<f64>,
    /// Analysts rating the stock strong buy. `null` when no count is available. On a free
    /// preview the counts are hidden: `withheldFields` names them, and the API can send 0 in
    /// their place, so check that list before you read a 0.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strong_buy: Option<i64>,
    /// Analysts rating the stock buy. `null` when no count is available. On a free preview the
    /// counts are hidden: `withheldFields` names them, and the API can send 0 in their place,
    /// so check that list before you read a 0.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy: Option<i64>,
    /// Analysts rating the stock hold. `null` when no count is available. On a free preview the
    /// counts are hidden: `withheldFields` names them, and the API can send 0 in their place,
    /// so check that list before you read a 0.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<i64>,
    /// Analysts rating the stock sell. `null` when no count is available. On a free preview the
    /// counts are hidden: `withheldFields` names them, and the API can send 0 in their place,
    /// so check that list before you read a 0.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell: Option<i64>,
    /// Analysts rating the stock strong sell. `null` when no count is available. On a free
    /// preview the counts are hidden: `withheldFields` names them, and the API can send 0 in
    /// their place, so check that list before you read a 0.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strong_sell: Option<i64>,
    /// As-of instant of the row in epoch seconds. Returned on every tier, free preview included.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_date: Option<String>,
    /// UTC observation instant in epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed_at_epoch: Option<i64>,
    /// `false` when the vendor panel did not come back that day and the distribution
    /// counts are carried forward.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts_observed: Option<bool>,
    /// The API's `currentPrice` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `targetLow` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_low: Option<f64>,
    /// The API's `targetMean` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_mean: Option<f64>,
    /// `null` in a free preview.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_median: Option<f64>,
    /// The API's `targetHigh` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_high: Option<f64>,
    /// The API's `numberOfAnalysts` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_analysts: Option<i64>,
    /// The API's `upsidePercent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upside_percent: Option<f64>,
    /// `null` in a free preview.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation_mean: Option<f64>,
    /// `null` in a free preview.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strong_buy: Option<i64>,
    /// `null` in a free preview.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy: Option<i64>,
    /// `null` in a free preview.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<i64>,
    /// `null` in a free preview.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell: Option<i64>,
    /// `null` in a free preview.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strong_sell: Option<i64>,
    /// The API's `consensusLabel` value.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Inclusive first date of the served window, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Inclusive last date of the served window, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Rows returned after the limit and any free-preview clipping.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Daily observations ordered by `snapshotDate` ascending.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firm: Option<String>,
    /// Always present; `null` when the publisher named nobody.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst_name: Option<String>,
    ///
    /// Known values: `"firm"`, `"analyst"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribution: Option<String>,
    /// The API's `priceTarget` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_target: Option<f64>,
    /// The API's `priorPriceTarget` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_price_target: Option<f64>,
    /// Publication date, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_on: Option<String>,
    /// The API's `daysBeforeMove` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days_before_move: Option<i64>,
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_id: Option<String>,
    /// When the observation was generated, in epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<i64>,
    /// First session date, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_start_date: Option<String>,
    /// Last session date, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_end_date: Option<String>,
    /// The API's `movePct` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_pct: Option<f64>,
    /// The API's `moveWindowSessions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_window_sessions: Option<i64>,
    /// The API's `lookbackDays` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
    /// Move-level counts remain intact in a free preview.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub covering_firms: Option<i64>,
    /// The API's `revisedWithMove` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revised_with_move: Option<i64>,
    /// The API's `revisedAgainstMove` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revised_against_move: Option<i64>,
    /// The API's `leftUnchanged` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_unchanged: Option<i64>,
    /// PRO: all recorded calls. FREE: up to five on the newest move.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `actionDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_date: Option<String>,
    /// The API's `firm` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firm: Option<String>,
    /// UPGRADE, DOWNGRADE, INITIATE, REITERATE, OTHER
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,
    /// The API's `fromGrade` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_grade: Option<String>,
    /// The API's `toGrade` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_grade: Option<String>,
    /// The price target the firm stated with this action, raw as stated on the day. `null`
    /// when the firm stated none or the row is not covered, never zero. PRO (and sample
    /// companies): every free preview row carries `null`. On `client.analyst().actions()`, rows
    /// dated before a split of the ticker carry `null`, because firms do not restate old
    /// targets. Absent on older responses.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_target: Option<f64>,
    /// The target the firm moved from, as stated with this action; read the pair as
    /// "400 to 200". `null` when we hold none, when the firm kept its target unchanged, and
    /// always when `priceTarget` is `null`. Same PRO and split rules as `priceTarget`.
    /// Absent on older responses.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_label: Option<String>,
    ///
    /// Known values: `"CURRENT_QUARTER"`, `"NEXT_QUARTER"`, `"CURRENT_YEAR"`, `"NEXT_YEAR"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// EPS basis of the company's latest reported quarter, which the estimate is assumed to
    /// share: `"gaap"`, `"adjusted"` or `"unknown"`. On the two quarter rows only.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_basis: Option<String>,
    /// Last day of the fiscal period the row estimates, ISO `"YYYY-MM-DD"`, in the company's
    /// own fiscal calendar. `null` when not known. Absent on older responses.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period_end: Option<String>,
    /// Fiscal quarter the row estimates, in the company's own fiscal calendar, such as
    /// `"Q3 2026"`: the same label as `fiscalQuarter` on the earnings calendar. Quarter rows
    /// only: `null` on the year rows, and `null` when the quarter is not established. Absent
    /// on older responses.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_quarter: Option<String>,
    /// Month and year in which the estimated quarter ends, such as `"Jan 2027"`, read from the
    /// row's fiscal period end. A quarter that closes in the first days of a month (a 52/53-week
    /// year) names that month. Quarter rows only: `null` on the year rows, and `null` when not
    /// established. Absent on older responses.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_period: Option<String>,
    /// Lowest analyst EPS estimate for the period.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_low: Option<f64>,
    /// Mean analyst EPS estimate for the period.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_mean: Option<f64>,
    /// Highest analyst EPS estimate for the period.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_high: Option<f64>,
    /// Analysts contributing to the estimate.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_analysts: Option<i64>,
    /// Lowest analyst revenue estimate for the period, in US dollars (absolute, not millions).
    /// `null` when the row carries no revenue estimate, which includes every company that does
    /// not report in US dollars. Absent on older responses.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_low: Option<f64>,
    /// Mean analyst revenue estimate, in US dollars. Same `null` rule as `revenueLow`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_mean: Option<f64>,
    /// Highest analyst revenue estimate, in US dollars. Same `null` rule as `revenueLow`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_high: Option<f64>,
    /// Analysts contributing a revenue estimate, counted separately from `numberOfAnalysts`.
    /// Same `null` rule as `revenueLow`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_label: Option<String>,
    /// ISO date `"YYYY-MM-DD"` the results were reported.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Consensus EPS estimate going into the report.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_eps: Option<f64>,
    /// Reported EPS.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_eps: Option<f64>,
    /// Basis `actual_eps` is stated on: `"gaap"`, `"adjusted"` or `"unknown"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_basis: Option<String>,
    /// Revenue the company reported for the quarter, in whole units of its statement currency.
    /// `None` when the quarter or its revenue line cannot be established.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_revenue: Option<f64>,
    /// As sent by the API: a fraction rounded to 2 decimals (0.07 = 7%), despite the name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surprise_percent: Option<f64>,
    /// Signed true percent: (actualEps - estimateEps) * 100 / abs(estimateEps),
    /// rounded half-up to 2 decimals. Null when either EPS is missing or the estimate
    /// is zero. The legacy surprisePercent fraction is unchanged.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surprise_pct: Option<f64>,
    /// `"SIGN_FLIP"` when the estimate and the reported EPS sit on opposite sides of zero,
    /// `"OUTSIZED"` when the surprise exceeds 100% of the estimate or the estimate is zero,
    /// `null` otherwise.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surprise_flag: Option<String>,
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The API's `estimates` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub estimates: Vec<AnalystEstimate>,
    /// The API's `surprises` value.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    /// Page size, from 1 to 500. Defaults to 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Number of matching actions to skip. Defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Filter by one or more of `UPGRADE`, `DOWNGRADE`, `INITIATE`, `REITERATE` and `OTHER`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_types: Option<Vec<String>>,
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

    /// Sets `actionTypes`. The client joins the values with commas.
    pub fn action_types<I, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<String>,
    {
        self.action_types = Some(values.into_iter().map(Into::into).collect());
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_date: Option<String>,
    /// The individual named on the note, or `null` when the report named nobody.
    /// Absent means the report did not identify one, never that the note did not happen.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst: Option<AnalystRef>,
    /// The API's `priceTarget` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_target: Option<f64>,
    /// The API's `adjPriceTarget` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adj_price_target: Option<f64>,
    /// The API's `priceWhenPosted` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_when_posted: Option<f64>,
    /// The API's `newsTitle` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_title: Option<String>,
    /// The API's `newsUrl` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_url: Option<String>,
    /// The API's `newsPublisher` value.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<String>,
    /// The API's `priorRating` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_rating: Option<String>,
    /// UPGRADE, DOWNGRADE, INITIATE, REITERATE, OTHER
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,
    /// ISO date of the action, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The API's `noteCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_count: Option<i64>,
    /// The API's `firstNote` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_note: Option<String>,
    /// The API's `lastNote` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_note: Option<String>,
    /// The API's `latestPriceTarget` value.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firm: Option<String>,
    /// Individuals we can name on this desk. Possibly empty: not every note names one.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub analysts: Vec<AnalystCoverageAnalyst>,
    /// This firm's price target notes in the window. `0` on a rating-only firm.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_count: Option<i64>,
    /// The API's `attributedNoteCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributed_note_count: Option<i64>,
    /// The API's `unattributedNoteCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unattributed_note_count: Option<i64>,
    /// ISO dates bounding this firm's notes. `null` on a rating-only firm.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_note: Option<String>,
    /// The API's `lastNote` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_note: Option<String>,
    /// The firm's most recent note. `null` on a rating-only firm, so read `noteCount` first.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_note: Option<AnalystNote>,
    /// The API's `firmRating` value.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy: Option<i64>,
    /// Hold-tier grades: Hold, Neutral, Equal-Weight, Market Perform.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<i64>,
    /// Sell-tier grades.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell: Option<i64>,
    /// No current rating on record (a price-target-only desk), or a grade we do not recognise.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unrated: Option<i64>,
    /// Every covering firm. Equals `firmCount`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Window actually applied after clamping, in days.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_days: Option<i64>,
    /// ISO date the response was built.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Firms with at least one note **or** one rating action in the window.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firm_count: Option<i64>,
    /// How many of `firmCount` appear on a rating action alone. Firms that published a
    /// target are `firmCount - ratingOnlyFirmCount`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating_only_firm_count: Option<i64>,
    /// The same firms split by the tier of their current rating. A different population from
    /// `strongBuy`..`strongSell` on the consensus endpoint, which report the provider's
    /// analyst survey rather than the firms in this book, so do not reconcile the two.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating_buckets: Option<AnalystRatingBuckets>,
    /// The API's `namedAnalystCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub named_analyst_count: Option<i64>,
    /// The API's `noteCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_count: Option<i64>,
    /// Notes that name an individual.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributed_note_count: Option<i64>,
    /// Notes that name no individual.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unattributed_note_count: Option<i64>,
    /// Plain-language statement of what an absent name means.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribution_note: Option<String>,
    /// Firm rows, most recently active first. PRO: all. FREE: 5.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firm: Option<String>,
    /// ISO date of the earliest note we hold from this analyst at this firm.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen: Option<String>,
    /// ISO date of the most recent one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
    /// The API's `mostRecent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent: Option<bool>,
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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `noteCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_count: Option<i64>,
    /// The API's `firstNote` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_note: Option<String>,
    /// The API's `lastNote` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_note: Option<String>,
    /// The API's `latestPriceTarget` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_price_target: Option<f64>,
    /// The API's `latestFirm` value.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub slug: String,
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `"sell_side_equity"`
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Where this analyst last published, which is not necessarily where they work today.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_firm: Option<String>,
    /// The API's `firms` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub firms: Vec<AnalystFirmTenure>,
    /// The API's `firstSeen` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen: Option<String>,
    /// The API's `lastSeen` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
    /// Price target notes attributed to this analyst.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_count: Option<i64>,
    /// Distinct tickers covered.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker_count: Option<i64>,
    /// PRO: the full book. FREE: the 5 most recently covered tickers.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_date: Option<String>,
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The firm this analyst published under at the time.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firm: Option<String>,
    /// The API's `priceTarget` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_target: Option<f64>,
    /// The API's `adjPriceTarget` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adj_price_target: Option<f64>,
    /// The API's `priceWhenPosted` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_when_posted: Option<f64>,
    /// The API's `newsTitle` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_title: Option<String>,
    /// The API's `newsUrl` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub news_url: Option<String>,
    /// The API's `newsPublisher` value.
    #[serde(default, deserialize_with = "crate::de::field")]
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
