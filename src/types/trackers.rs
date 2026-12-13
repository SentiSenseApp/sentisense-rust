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
    pub tracker_id: String,
    /// The API's `displayName` value.
    pub display_name: String,
    /// Coarse grouping for hub filtering: `"institutional"`, `"epidemiology"`, etc.
    pub category: String,
    /// Sentence-long subtitle for hub cards + API discovery.
    pub description: String,
    /// Renderer hint: `"table"`, `"choropleth"`, `"timeseries"`, `"heatmap"`.
    pub view_type: String,
    /// Access tier: `"free"` or `"pro"`. A `pro` tracker truncates to a free preview for FREE callers; a `free` tracker returns the full snapshot to everyone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_tier: Option<String>,
    /// Fragment on `/methodology` explaining the tracker (e.g. `"#institution-rankings"`).
    pub methodology_anchor: String,
    /// Expected snapshot refresh cadence, in seconds. Informational.
    #[serde(deserialize_with = "crate::de::i64")]
    pub refresh_interval_seconds: i64,
    /// Canonical detail URL (e.g. `"/api/v1/trackers/institution-concentration"`).
    pub canonical_url: String,
    /// What this tracker accepts through `client.trackers().get(id, { filter })`: one entry per
    /// key, each with the complete list of accepted values. Absent on a tracker with no filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<TrackerFilter>>,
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
    pub key: String,
    /// The complete list of accepted values, e.g. `["AZ", "FEDERAL", "TX"]`.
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
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub rank: Option<i64>,
    /// Stable identifier for the entity (CIK, ticker, etc.).
    pub row_id: String,
    /// Display name.
    pub name: String,
    /// Optional category tag (e.g. `"HEDGE_FUND"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Optional canonical link to the entity behind the row (e.g. `"/institutions/Berkshire-Hathaway"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Per-cell metric values; each carries its own label and unit.
    pub metrics: Vec<TrackerMetricValue>,
    /// The stock symbol the row is about, when it is about one company. Absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// ISO calendar day (`YYYY-MM-DD`) a row's stated term ends. Absent when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_date: Option<String>,
    /// Two-letter state codes a record names (`data-center-moratoriums` company filings). A row
    /// appears under a `state` filter for each of them. Absent when it names none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub states_named: Option<Vec<String>>,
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
    pub label: String,
    /// The API's `value` value.
    pub value: serde_json::Value,
    /// The API's `unit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The API's `trend` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trend: Option<String>,
    /// Primary-source URL for this cell's value, when the tracker is citation-backed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    /// Short quote from the primary source supporting this cell's value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_quote: Option<String>,
    /// The period this cell refers to (e.g. "2025", "2026-YTD"), when it varies per row.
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
    pub label: String,
    /// The API's `value` value.
    pub value: serde_json::Value,
    /// The API's `unit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The API's `asOf` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// The API's `methodologyNote` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methodology_note: Option<String>,
    /// The API's `trend` value.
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo_id: Option<String>,
    /// Two-letter ISO country code, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iso_code: Option<String>,
    /// FIPS code with leading zeros preserved (e.g. `"06"`), when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fips: Option<String>,
    /// The API's `name` value.
    pub name: String,
    /// The API's `metrics` value.
    pub metrics: Vec<TrackerMetricValue>,
    /// The API's `lastEvent` value.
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The API's `url` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The API's `summary` value.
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
    pub date: String,
    /// The API's `label` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The API's `values` value.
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
    pub id: String,
    /// The API's `title` value.
    pub title: String,
    /// The API's `status` value.
    pub status: String,
    /// The API's `asOf` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// The API's `severity` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    /// The API's `geoIds` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo_ids: Option<Vec<String>>,
    /// The API's `metrics` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<Vec<TrackerMetricValue>>,
    /// The API's `summary` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The API's `sources` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<TrackerSourceRef>>,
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
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub tier: Option<i64>,
    /// The API's `source` value.
    pub source: String,
    /// The API's `publishedAt` value.
    pub published_at: String,
    /// The API's `url` value.
    pub url: String,
    /// The API's `summary` value.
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
    pub name: String,
    /// The API's `url` value.
    pub url: String,
    /// The API's `date` value.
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
    pub tracker_id: String,
    /// Optional sub-scope (e.g. `"us"` for hantavirus). Null for unscoped trackers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// The API's `schemaVersion` value.
    pub schema_version: String,
    /// The API's `displayName` value.
    pub display_name: String,
    /// The API's `description` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Renderer hint: `"table"`, `"choropleth"`, `"timeseries"`, `"heatmap"`.
    pub view_type: String,
    /// Free-form "data as of" label (typically a quarter, date, or week).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// The API's `generatedAt` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<String>,
    /// The API's `generatedBy` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_by: Option<String>,
    /// Optional Markdown narrative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub narrative: Option<String>,
    /// The API's `headline` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<Vec<TrackerHeadlineMetric>>,
    /// The API's `geo` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo: Option<Vec<TrackerGeoEntry>>,
    /// The API's `timeSeries` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_series: Option<Vec<TrackerTimeSeriesPoint>>,
    /// Populated when `viewType === "table"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<Vec<TrackerTableRow>>,
    /// The API's `events` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<TrackerEvent>>,
    /// The API's `signals` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signals: Option<Vec<TrackerSignal>>,
    /// The API's `sources` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<TrackerSourceRef>>,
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
    pub is_preview: bool,
    /// `"PRO_REQUIRED"` for FREE callers on a gated tracker; otherwise `null`.
    ///
    /// Known values: `"PRO_REQUIRED"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_reason: Option<String>,
    /// Full row count before truncation. Only set on preview responses.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub total_count: Option<i64>,
    /// How to lift the gate. Only set on preview responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// The API's `data` value.
    pub data: TrackerSnapshot,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
