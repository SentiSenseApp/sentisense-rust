//! Indexes: composite scalars tracked over time.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Per-index discovery row returned by `client.indexes().list()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct IndexListing {
    /// The API's `indexId` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub index_id: String,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// One-sentence summary, suitable for a card subtitle.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Output scale: `"SENTIMENT"` (signed, -1 to +1) or `"PERCENT_0_100"`. Set axis bounds from this, not from the id.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<String>,
    /// Access tier: `"free"` or `"pro"`. Every index is `"free"` today; read it rather than assuming.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_tier: Option<String>,
    /// Richest view of this index, which is NOT always the detail route. Market
    /// Mood points at `/api/v2/market-mood`, which carries a phase band, weekly
    /// change, per-signal breakdown and per-sector map that the shared envelope
    /// cannot hold. Every advertised `indexId` still resolves on
    /// `client.indexes().get()`, so a generic client can iterate the listing without
    /// special-casing anything.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canonical_url: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Discovery envelope returned by `client.indexes().list()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct IndexListResponse {
    /// The API's `indexes` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub indexes: Vec<IndexListing>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One entity's row in a basket index's constituent breakdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct IndexConstituent {
    /// Ontology entity id, resolvable via the entities API.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_entity_id: Option<String>,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The entity's role in this basket; the role is what carries the weight.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Relative weight on this date. `0` when `staleness` is `"OUT_OF_SEGMENT"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f64>,
    /// The entity's own reading.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Mentions behind that reading in the lookback window.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions_count: Option<i64>,
    /// `"FRESH"` (mentioned inside the lookback), `"CARRIED_FORWARD"` (last known
    /// value standing in), `"EXCLUDED"` (no usable reading, renormalized out), or
    /// `"OUT_OF_SEGMENT"` (not in the basket on this date, reported only for
    /// transparency).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub staleness: Option<String>,
    /// Reserved. The API currently returns `null` here on every constituent, so do
    /// not build on it. To get the same number today, compute `weight * value`
    /// over the sum of `weight` across constituents whose `staleness` is not
    /// `"EXCLUDED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contribution: Option<f64>,
    /// Detail page for the entity, or `null` when there is no resolvable target.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Latest reading for one index, returned by `client.indexes().get()`.
///
/// Two archetypes share this envelope, and the difference is load-bearing. A
/// **basket** index (`fed-sentiment`, `ai-sentiment`) weight-averages tracked
/// entities, so `constituents`, `basketSize`, `coverage` and `totalMentions`
/// describe how the headline was built. A **composite** index (`market-mood`) is
/// built from signals rather than entities, so those four are `null` *by
/// construction*, not because data is missing. Branch on them; never treat
/// `null` there as an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct IndexSnapshot {
    /// The API's `indexId` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub index_id: String,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Date the reading covers, `"YYYY-MM-DD"`. Bucket start for weekly indexes.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// The headline scalar, on `scale`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// The API's `scale` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<String>,
    /// Constituents that actually contributed. `null` on a composite index.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<i64>,
    /// Constituents in the basket on this date. `null` on a composite index.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basket_size: Option<i64>,
    /// Mentions behind the reading. `null` on a composite index.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_mentions: Option<i64>,
    /// How the value was computed, and what any `null` fields mean.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methodology_note: Option<String>,
    /// Per-entity breakdown. `null` on a composite index.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub constituents: Vec<IndexConstituent>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One point on an index's scalar series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct IndexHistoryPoint {
    /// `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The API's `value` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Mean of the published `value`s dated in the `smoothing_days` calendar days ending at this
    /// point, this point included, on the same scale as `value`. `None` when fewer than 4 of
    /// those days have a reading, and on an index that serves no smoothed line.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smoothed: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Historical series returned by `client.indexes().history()`.
///
/// Point spacing follows the index, not the calendar: a weekly index emits one
/// point per Monday-Sunday bucket, a daily index one per day, and Market Mood
/// trading days only. Thin or low-coverage buckets are withheld rather than
/// published, so `history` can be shorter than `days` and can contain gaps. Plot
/// against `date`; never assume a fixed interval, and never read a missing date
/// as zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct IndexHistoryResponse {
    /// The API's `indexId` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub index_id: String,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The API's `scale` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<String>,
    /// The window you requested, echoed back.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// Calendar days behind each point's `smoothed`: 7 for a daily index, `None` for an index
    /// that serves no smoothed line (weekly indexes, Market Mood).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smoothing_days: Option<i64>,
    /// The API's `history` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub history: Vec<IndexHistoryPoint>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
