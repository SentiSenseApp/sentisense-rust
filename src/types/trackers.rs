//! Trackers: observational data products in one snapshot envelope.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Per-tracker discovery row returned by `client.trackers().list()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerListing {
    /// The API's `trackerId` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub tracker_id: String,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Coarse grouping for hub filtering: `"institutional"`, `"epidemiology"`, etc.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Sentence-long subtitle for hub cards + API discovery.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Renderer hint: `"table"`, `"choropleth"`, `"timeseries"`, `"heatmap"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_type: Option<String>,
    /// Access tier: `"free"` or `"pro"`. A `pro` tracker truncates to a free preview for FREE callers; a `free` tracker returns the full snapshot to everyone.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_tier: Option<String>,
    /// Fragment on `/methodology` explaining the tracker (e.g. `"#institution-rankings"`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methodology_anchor: Option<String>,
    /// Expected snapshot refresh cadence, in seconds. Informational.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_interval_seconds: Option<i64>,
    /// Canonical detail URL (e.g. `"/api/v1/trackers/institution-concentration"`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canonical_url: Option<String>,
    /// What this tracker accepts through `client.trackers().get(id, { filter })`: one entry per
    /// key, each with the complete list of accepted values. Absent on a tracker with no filters.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub filters: Vec<TrackerFilter>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One filter a tracker accepts, as listed by `client.trackers().list()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerFilter {
    /// Filter name, e.g. `"state"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The complete list of accepted values, e.g. `["AZ", "FEDERAL", "TX"]`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub values: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Discovery envelope returned by `client.trackers().list()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerListResponse {
    /// The API's `trackers` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub trackers: Vec<TrackerListing>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One row of a `viewType: "table"` tracker: a ranked leaderboard cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerTableRow {
    /// 1-based rank on the sort the tracker is built for; may be null.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<i64>,
    /// Stable identifier for the entity (CIK, ticker, etc.).
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub row_id: String,
    /// Display name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional category tag (e.g. `"HEDGE_FUND"`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Optional canonical link to the entity behind the row (e.g. `"/institutions/Berkshire-Hathaway"`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Per-cell metric values; each carries its own label and unit.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub metrics: Vec<TrackerMetricValue>,
    /// The stock symbol the row is about, when it is about one company. Absent otherwise.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// ISO calendar day (`YYYY-MM-DD`) a row's stated term ends. Absent when it has none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_date: Option<String>,
    /// Two-letter state codes a record names (`data-center-moratoriums` company filings). A row
    /// appears under a `state` filter for each of them. Absent when it names none.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub states_named: Vec<String>,
    /// Handle of the entity the row is about, when it has one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// `market-heatmap`: GICS sector, or `"Unclassified"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sector: Option<String>,
    /// `market-heatmap`: industry, finer than the sector.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    /// `market-heatmap`: market capitalization in US dollars.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<f64>,
    /// `market-heatmap`: price, delayed about 15 minutes.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// `market-heatmap`: previous close.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_close: Option<f64>,
    /// `market-heatmap`: change from the previous close, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// `market-heatmap`: shares traded.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// `market-heatmap`: when the quote is from, as an ISO instant. Absent outside regular
    /// hours.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_as_of: Option<String>,
    /// `market-heatmap`: seven-day mean sentiment, from -1 to 1. Absent on a free preview, like
    /// the four fields below.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment7d: Option<f64>,
    /// `market-heatmap`: change of `sentiment7d` over a week.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment_change7d: Option<f64>,
    /// `market-heatmap`: today's SentiSense Score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentisense_score: Option<f64>,
    /// `market-heatmap`: today's mentions in standard deviations from their 30-day baseline.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions_z: Option<f64>,
    /// `market-heatmap`: options interest, for tickers with options coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_interest_score: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A labeled quantitative reading attached to a row, geo region, or
/// time-series point. `value` is JSON because it can be a number or a
/// status string ("Severe", "Resolved") without forcing a separate type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerMetricValue {
    /// The API's `label` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The API's `value` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
    /// The API's `unit` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The API's `trend` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trend: Option<String>,
    /// Primary-source URL for this cell's value, when the tracker is citation-backed.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    /// Short quote from the primary source supporting this cell's value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_quote: Option<String>,
    /// The period this cell refers to (e.g. "2025", "2026-YTD"), when it varies per row.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_label: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Top-of-page stat tile. A tracker may have 0–N headline metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerHeadlineMetric {
    /// The API's `label` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The API's `value` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
    /// The API's `unit` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The API's `asOf` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// The API's `methodologyNote` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methodology_note: Option<String>,
    /// The API's `trend` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trend: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One geographic row for a `viewType: "choropleth"` tracker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerGeoEntry {
    /// The API's `geoId` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo_id: Option<String>,
    /// Two-letter ISO country code, when applicable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iso_code: Option<String>,
    /// FIPS code with leading zeros preserved (e.g. `"06"`), when applicable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fips: Option<String>,
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The API's `metrics` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub metrics: Vec<TrackerMetricValue>,
    /// The API's `lastEvent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_event: Option<TrackerGeoEntryLastEvent>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Inline object type of `TrackerGeoEntryLastEvent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerGeoEntryLastEvent {
    /// The API's `date` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The API's `url` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The API's `summary` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One point on a time series for a `viewType: "timeseries"` tracker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerTimeSeriesPoint {
    /// Free-form date string; trackers pick the granularity.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The API's `label` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The API's `values` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub values: Vec<TrackerMetricValue>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A notable event (outbreak, disruption, enforcement action).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerEvent {
    /// The API's `id` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub id: String,
    /// The API's `title` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The API's `status` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The API's `asOf` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// The API's `severity` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    /// The API's `geoIds` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub geo_ids: Vec<String>,
    /// The API's `metrics` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub metrics: Vec<TrackerMetricValue>,
    /// The API's `summary` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The API's `sources` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub sources: Vec<TrackerSourceRef>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Recent news/alert signal. `tier`: 1=authoritative, 2=secondary, 3=mainstream press.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerSignal {
    /// The API's `tier` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<i64>,
    /// The API's `source` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The API's `publishedAt` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    /// The API's `url` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The API's `summary` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Citation reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerSourceRef {
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The API's `url` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The API's `date` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Standardized envelope every tracker returns. Exactly one of the payload
/// fields (`rows`, `geo`, `timeSeries`) is populated based on `viewType`;
/// `headline`, `events`, `signals`, `sources`, and `narrative` are
/// companion fields that may appear on any tracker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerSnapshot {
    /// The API's `trackerId` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub tracker_id: String,
    /// Optional sub-scope (e.g. `"us"` for hantavirus). Null for unscoped trackers.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// The API's `schemaVersion` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<String>,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The API's `description` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Renderer hint: `"table"`, `"choropleth"`, `"timeseries"`, `"heatmap"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_type: Option<String>,
    /// Free-form "data as of" label (typically a quarter, date, or week).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// The API's `generatedAt` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<String>,
    /// The API's `generatedBy` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_by: Option<String>,
    /// Optional Markdown narrative.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub narrative: Option<String>,
    /// The API's `headline` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub headline: Vec<TrackerHeadlineMetric>,
    /// The API's `geo` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub geo: Vec<TrackerGeoEntry>,
    /// The API's `timeSeries` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub time_series: Vec<TrackerTimeSeriesPoint>,
    /// Populated when `viewType === "table"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub rows: Vec<TrackerTableRow>,
    /// The API's `events` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub events: Vec<TrackerEvent>,
    /// The API's `signals` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub signals: Vec<TrackerSignal>,
    /// The API's `sources` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub sources: Vec<TrackerSourceRef>,
    /// What this tracker adds about the whole board. The API docs list the keys per tracker.
    #[serde(default, deserialize_with = "crate::de::object")]
    pub meta: serde_json::Map<String, serde_json::Value>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Wire response from `client.trackers().get()`. The snapshot is at `.data`;
/// for FREE callers on a PRO-gated tracker, `isPreview` is `true`, `data`
/// carries a truncated row set, and `totalCount` reports the full set size.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TrackerSnapshotResponse {
    /// The API's `isPreview` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub is_preview: bool,
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// `"PRO_REQUIRED"` for FREE callers on a gated tracker; otherwise `null`.
    ///
    /// Known values: `"PRO_REQUIRED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_reason: Option<String>,
    /// Full row count before truncation. Only set on preview responses.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// How to lift the gate. Only set on preview responses.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// The API's `data` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<TrackerSnapshot>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
