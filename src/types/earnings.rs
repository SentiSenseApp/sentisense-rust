//! Earnings analysis, recent reporters, reactions, statistics and rankings.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// One KPI card on a reported quarter.
///
/// `value` and `yoy` are display strings, already formatted (`"$109.4B"`,
/// `"+16% YoY"`), not numbers to compute with. `yoy` is absent when the quarter
/// carries no year-over-year comparison for that line, which is common on
/// call highlights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsKpiHighlight {
    /// The API's `label` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The API's `value` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// The API's `yoy` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yoy: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A citation backing a reported quarter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsSource {
    /// The API's `title` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The API's `url` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One fiscal quarter of the earnings analysis report, from
/// `client.earnings().summaries()`.
///
/// The wire shape depends on the caller's tier, so branch on the envelope's
/// `isPreview` rather than on field presence. `fiscalPeriod`, `reportDate`,
/// `headline`, `hasTranscript`, `generatedAt` and `source` arrive on both tiers.
///
/// PRO adds the bodies: `summaryMd`, the full `kpiHighlights`, `guidance`,
/// `transcriptSummaryMd`, `transcriptHighlights`, `transcriptGeneratedAt` and
/// `sources`.
///
/// The FREE preview replaces those bodies with shape: up to two `kpiHighlights`
/// cards (without `yoy`) plus `kpiHighlightCount`, the section titles in
/// `summaryTopics` and `transcriptTopics`, and `hasGuidance` with
/// `guidanceDirection` in place of the guidance language. It never carries a
/// body, a KPI history, or a guidance figure.
///
/// Absence is explicit: a quarter with no call summary sets `hasTranscript` to
/// `false` rather than dropping the concept, so a client can say "no call
/// summary yet" instead of rendering nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsQuarter {
    /// Display fiscal period, e.g. `"Q2 FY2026"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period: Option<String>,
    /// Date the results were reported, ISO calendar day `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// One-line editorial summary of the quarter.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// True when a summary of the earnings call exists for this quarter.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_transcript: Option<bool>,
    /// When the quarter summary was generated, epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<i64>,
    /// Provenance of the quarter summary.
    ///
    /// Known values: `"press_release"`, `"transcript"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// PRO: markdown body summarizing the reported results.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_md: Option<String>,
    /// PRO carries the full set; a preview carries up to two cards without `yoy`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub kpi_highlights: Vec<EarningsKpiHighlight>,
    /// PRO: forward-guidance language as reported. Absent when the quarter carries none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance: Option<String>,
    /// PRO: markdown body summarizing the call. Absent when `hasTranscript` is false.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcript_summary_md: Option<String>,
    /// PRO: call-specific highlights. Absent when there is no call summary.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub transcript_highlights: Vec<EarningsKpiHighlight>,
    /// PRO: when the call summary was generated, epoch seconds. Can post-date `generatedAt`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcript_generated_at: Option<i64>,
    /// PRO: citations backing the quarter.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub sources: Vec<EarningsSource>,
    /// Preview: how many KPI cards the full quarter carries.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kpi_highlight_count: Option<i64>,
    /// Preview: section titles of the summary, never body text.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub summary_topics: Vec<String>,
    /// Preview: section titles of the call summary, never body text.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub transcript_topics: Vec<String>,
    /// Preview: whether the quarter carries guidance at all.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_guidance: Option<bool>,
    /// Preview: the direction only, in place of the guidance language.
    ///
    /// Known values: `"RAISED"`, `"CUT"`, `"HELD"`, `"MIXED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance_direction: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One company that reported inside the recent window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RecentEarningsEntry {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Display fiscal period, e.g. `"Q2 FY2026"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period: Option<String>,
    /// Date the results were reported, ISO calendar day `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// The API's `headline` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// True when a summary of the earnings call exists for this quarter.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_transcript_summary: Option<bool>,
    /// Latest content written for this quarter, epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One measured session move following an earnings announcement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsReaction {
    /// Date the results were announced, ISO calendar day `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Always present. `null` means the reacting session was inferred.
    ///
    /// Known values: `"AMC"`, `"BMO"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timing: Option<String>,
    /// Close immediately before the reaction session.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_close: Option<f64>,
    /// Close of the reaction session.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_close: Option<f64>,
    /// Signed percent change from `priorClose` to `nextClose`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_pct: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Up to twelve measured earnings reactions for one ticker, newest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsReactionsResponse {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Date the response was produced, ISO calendar day `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// The API's `reactions` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub reactions: Vec<EarningsReaction>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Calendar span covered by an earnings-statistics block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsStatisticsWindow {
    /// Stable cache key for this span.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The API's `kind` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Inclusive first day, ISO `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Inclusive last day, ISO `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Counts, rates, and measured moves for one earnings outcome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsOutcomeStatistics {
    /// The API's `count` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// `count` divided by all classified events; `null` when the denominator is zero.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,
    /// The API's `withReaction` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_reaction: Option<i64>,
    /// The API's `fell` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fell: Option<i64>,
    /// The API's `rose` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rose: Option<i64>,
    /// The API's `flat` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flat: Option<i64>,
    /// `fell` divided by `withReaction`; `null` when the denominator is zero.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fell_rate: Option<f64>,
    /// Mean signed session move as a percent, or `null` when no move is available.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_move_pct: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Trailing comparison span for an earnings-statistics window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsStatisticsBaseline {
    /// The API's `window` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<EarningsStatisticsWindow>,
    /// The API's `classifiedEvents` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classified_events: Option<i64>,
    /// The API's `completedReactions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_reactions: Option<i64>,
    /// The API's `distinctTickers` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distinct_tickers: Option<i64>,
    /// The API's `beatRate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beat_rate: Option<f64>,
    /// The API's `beatsFellRate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beats_fell_rate: Option<f64>,
    /// The API's `coverageRatio` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage_ratio: Option<f64>,
    /// The API's `sufficientData` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sufficient_data: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Signed differences from the trailing baseline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsStatisticsDeviation {
    /// The API's `beatRate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beat_rate: Option<f64>,
    /// The API's `beatsFellRate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beats_fell_rate: Option<f64>,
    /// The API's `beatRateIsMaterial` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beat_rate_is_material: Option<bool>,
    /// The API's `beatsFellRateIsMaterial` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beats_fell_rate_is_material: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Publication and materiality thresholds used for the statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsStatisticsThresholds {
    /// The API's `minClassifiedEvents` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_classified_events: Option<i64>,
    /// The API's `minCoverageRatio` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_coverage_ratio: Option<f64>,
    /// The API's `baselineWeeks` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_weeks: Option<i64>,
    /// The API's `beatRateDeviation` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beat_rate_deviation: Option<f64>,
    /// The API's `reactionDivergence` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reaction_divergence: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Market-wide earnings outcomes and their realized price reactions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsStatistics {
    /// The API's `calculationVersion` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculation_version: Option<String>,
    /// When the figures were computed, epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<i64>,
    /// The API's `window` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<EarningsStatisticsWindow>,
    /// The API's `eventsInWindow` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events_in_window: Option<i64>,
    /// The API's `classifiedEvents` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classified_events: Option<i64>,
    /// The API's `unclassifiedEvents` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unclassified_events: Option<i64>,
    /// The API's `distinctTickers` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distinct_tickers: Option<i64>,
    /// The API's `completedReactions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_reactions: Option<i64>,
    /// The API's `pendingReactions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_reactions: Option<i64>,
    /// Completed reactions divided by classified events.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage_ratio: Option<f64>,
    /// The API's `sufficientData` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sufficient_data: Option<bool>,
    /// Absent when `sufficientData` is true.
    ///
    /// Known values: `"SAMPLE_BELOW_FLOOR"`, `"COVERAGE_BELOW_FLOOR"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insufficient_data_reason: Option<String>,
    /// The API's `beat` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beat: Option<EarningsOutcomeStatistics>,
    /// The API's `miss` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miss: Option<EarningsOutcomeStatistics>,
    /// The API's `inline` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline: Option<EarningsOutcomeStatistics>,
    /// Mean signed session move as a percent, or `null` when no move is available.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_move_pct: Option<f64>,
    /// Absent on `trailing_52w` and `all_time`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline: Option<EarningsStatisticsBaseline>,
    /// Absent when there is no baseline.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deviation: Option<EarningsStatisticsDeviation>,
    /// The API's `thresholds` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thresholds: Option<EarningsStatisticsThresholds>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One recently reported company in the earnings ranking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RankedReportedEarnings {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// ISO calendar day `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// The API's `fiscalPeriod` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period: Option<String>,
    /// The API's `headline` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// The API's `hasTranscriptSummary` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_transcript_summary: Option<bool>,
    /// The API's `estimateEps` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_eps: Option<f64>,
    /// The API's `actualEps` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_eps: Option<f64>,
    /// Signed percent. Omitted when either EPS figure is missing, the estimate is zero, or
    /// `surpriseFlag` is present.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surprise_pct: Option<f64>,
    /// Why `surprisePct` is withheld: `"SIGN_FLIP"` when the estimate and the reported EPS sit on
    /// opposite sides of zero, `"OUTSIZED"` when the surprise exceeds 100% of the absolute estimate
    /// or the estimate is zero. Both nearly always mean the two figures are not on one basis.
    /// `estimateEps`, `actualEps` and `outcome` are still served. Absent otherwise.
    ///
    /// Known values include `"SIGN_FLIP"`, `"OUTSIZED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surprise_flag: Option<String>,
    ///
    /// Known values: `"BEAT"`, `"MISS"`, `"INLINE"`, `"UNCLASSIFIED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// Signed percent of the reacting session.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_pct: Option<f64>,
    /// The API's `reactionPending` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reaction_pending: Option<bool>,
    /// Signed percent, present only while the reacting session is trading.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_reaction_pct: Option<f64>,
    /// The extended-hours move in signed percent, against the report day's regular close. Present
    /// from 16:00 ET on the report date until the reacting session opens at 09:30 ET (across the
    /// weekend for a Friday report), for a company whose calendar entry says it reports after the
    /// close, and only while `movePct` and `liveReactionPct` are both absent; `reactionPending` stays
    /// true alongside it. Once pre-market trading has begun on the reacting morning it can carry the
    /// pre-market move, against the same close. Omitted otherwise. Read it as the extended-hours move,
    /// not as the reaction: `movePct`, which replaces it, covers a different interval.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_hours_reaction_pct: Option<f64>,
    /// The API's `awaitingConsensus` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub awaiting_consensus: Option<bool>,
    /// US dollars.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<f64>,
    /// 7-day average SentiSense Score. Signed and unbounded.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentisense_score7d: Option<f64>,
    /// 7-day average Score minus the 30-day average, in signed score units. Positive means strengthening.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_change7d: Option<f64>,
    /// Ranking importance from 0 to 1.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub importance: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One upcoming company in the earnings ranking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RankedUpcomingEarnings {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Omitted when the calendar entry carries no company name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// ISO calendar day `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earnings_date: Option<String>,
    /// Omitted when no timing value is available, which is different from the explicit
    /// `"unknown"`.
    ///
    /// Known values: `"before_open"`, `"after_close"`, `"during_market"`, `"unknown"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earnings_time: Option<String>,
    /// The API's `confirmed` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed: Option<bool>,
    /// The API's `estimatedEps` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_eps: Option<f64>,
    /// US dollars.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<f64>,
    /// 7-day average SentiSense Score. Signed and unbounded.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentisense_score7d: Option<f64>,
    /// 7-day average Score minus the 30-day average, in signed score units. Positive means strengthening.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_change7d: Option<f64>,
    /// Ranking importance from 0 to 1.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub importance: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A ranked earnings window and the rows returned for it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
#[serde(bound(deserialize = "T: serde::de::DeserializeOwned"))]
pub struct RankedEarningsSection<T> {
    /// Inclusive first day, ISO `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_start: Option<String>,
    /// Inclusive last day, ISO `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_end: Option<String>,
    /// Full event count before tier or limit truncation.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_in_window: Option<i64>,
    /// The API's `rows` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub rows: Vec<T>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Recently reported and upcoming earnings ranked by importance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RankedEarnings {
    /// When the ranking was computed, epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<i64>,
    /// The API's `reported` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported: Option<RankedEarningsSection<RankedReportedEarnings>>,
    /// The API's `upcoming` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upcoming: Option<RankedEarningsSection<RankedUpcomingEarnings>>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.earnings().summaries()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetEarningsSummariesOptions {
    /// Max quarters returned, 1 to 40. Omitted, the API applies its own default
    /// of 12. A FREE key receives one quarter whatever you pass.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetEarningsSummariesOptions {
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

/// Options for `client.earnings().recent()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetRecentEarningsOptions {
    /// Look-back window in days, 1 to 31. Omitted, the API applies its own default of 7.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// Max rows returned, 1 to 100. Omitted, the API applies its own default of 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetRecentEarningsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.earnings().statistics()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetEarningsStatisticsOptions {
    /// Statistics window. Omitted, the API uses `last_completed_week`.
    ///
    /// Known values: `"last_completed_week"`, `"week_to_date"`, `"trailing_52w"`, `"all_time"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
}

impl GetEarningsStatisticsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `window`.
    pub fn window(mut self, value: impl Into<String>) -> Self {
        self.window = Some(value.into());
        self
    }
}

/// Options for `client.earnings().ranked()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetRankedEarningsOptions {
    /// Reported look-back window, 1 to 31. Omitted, the API uses 14.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_days: Option<i64>,
    /// Maximum reported rows, 1 to 50. Omitted, the API uses 12.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_limit: Option<i64>,
    /// Upcoming window, 1 to 31. Omitted, the API uses 7.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upcoming_days: Option<i64>,
    /// Maximum upcoming rows, 1 to 50. Omitted, the API uses 12.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upcoming_limit: Option<i64>,
}

impl GetRankedEarningsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `reportedDays`.
    pub fn reported_days(mut self, value: impl Into<i64>) -> Self {
        self.reported_days = Some(value.into());
        self
    }

    /// Sets `reportedLimit`.
    pub fn reported_limit(mut self, value: impl Into<i64>) -> Self {
        self.reported_limit = Some(value.into());
        self
    }

    /// Sets `upcomingDays`.
    pub fn upcoming_days(mut self, value: impl Into<i64>) -> Self {
        self.upcoming_days = Some(value.into());
        self
    }

    /// Sets `upcomingLimit`.
    pub fn upcoming_limit(mut self, value: impl Into<i64>) -> Self {
        self.upcoming_limit = Some(value.into());
        self
    }
}

/// What lifts the gate on a preview response, in a form you can show a user directly.
///
/// Present only when `isPreview` is `true`. Every field is optional: the copy and the
/// offer are set server-side and can change without an SDK release, so read what is
/// there rather than depending on any one field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct UpgradeHint {
    /// Plan that lifts the gate, e.g. `"PRO"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// One sentence naming what was withheld. Safe to show verbatim.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Current price, including any active discount code.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<String>,
    /// Where to complete the upgrade.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// What an automated caller should do with this object.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relay: Option<String>,
    /// Tickers whose full data a FREE key can read (the sample companies). Sent on a
    /// `PRO_REQUIRED` preview only.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub sample_tickers: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A free key's monthly allowance of full options dossiers, as reported on the options summary
/// envelope by `stocks().options_summary()`.
///
/// The allowance belongs to the account, so every key on it draws from one count, and another
/// request can spend it between two of your calls. Branch on `isPreview` for what a response
/// is; read this for how many full dossiers are left.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct DossierAllowance {
    /// Full dossiers the account receives per calendar month.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Full dossiers left after this call, never negative: `0` on the last full dossier and on
    /// every headline preview. A sample company's dossier leaves it unchanged.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining: Option<i64>,
    /// When the allowance next resets, as Unix epoch seconds: the start of the first day of next
    /// month, Eastern time.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resets_at: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
