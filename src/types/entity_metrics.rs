//! Time-series metrics for stocks and ontology entities.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Options for `client.entity_metrics().metrics()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricsOptions {
    /// Metric to retrieve. Defaults to `"sentiment"`.
    ///
    /// Known values: `"mentions"`, `"sentiment"`, `"sentisense_score"`, `"sentisense_rating"`, `"social_dominance"`, `"creators"`, `"app_review_count"`, `"app_rating"`, `"app_all_ratings_count"`, `"app_all_ratings_avg"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// Start of the time range (epoch milliseconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<i64>,
    /// End of the time range (epoch milliseconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    /// Maximum number of data points to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_data_points: Option<i64>,
}

impl MetricsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `metricType`.
    pub fn metric_type(mut self, value: impl Into<String>) -> Self {
        self.metric_type = Some(value.into());
        self
    }

    /// Sets `startTime`.
    pub fn start_time(mut self, value: i64) -> Self {
        self.start_time = Some(value);
        self
    }

    /// Sets `endTime`.
    pub fn end_time(mut self, value: i64) -> Self {
        self.end_time = Some(value);
        self
    }

    /// Sets `maxDataPoints`.
    pub fn max_data_points(mut self, value: impl Into<i64>) -> Self {
        self.max_data_points = Some(value.into());
        self
    }
}

/// Options for `client.entity_metrics().distribution()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricDistributionOptions {
    /// Dimension to break the metric down by. Defaults to `"source"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension: Option<String>,
    /// Start of the window (epoch milliseconds). Omit both for the API's default, the last 7 days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<i64>,
    /// End of the window (epoch milliseconds). Defaults to now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
}

impl MetricDistributionOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `dimension`.
    pub fn dimension(mut self, value: impl Into<String>) -> Self {
        self.dimension = Some(value.into());
        self
    }

    /// Sets `startTime`.
    pub fn start_time(mut self, value: i64) -> Self {
        self.start_time = Some(value);
        self
    }

    /// Sets `endTime`.
    pub fn end_time(mut self, value: i64) -> Self {
        self.end_time = Some(value);
        self
    }
}

/// The value envelope on a `ServingMetric`. For a count metric (e.g. `mentions`) the
/// scalar is `value` directly (a number); for a value metric (e.g. `sentiment`, a polarity in
/// [-1, 1]) it is nested one level deeper at `value.value`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ServingMetricValue {
    /// The API's `value` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
    /// The API's `type` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The API's `valueType` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_type: Option<String>,
    /// What the metric adds to its reading, where it does: `bull`, `bear` and `directional`
    /// counts behind the SentiSense Score, the letter behind the Rating.
    #[serde(default, deserialize_with = "crate::de::object")]
    pub properties: serde_json::Map<String, serde_json::Value>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.entity_metrics().metrics()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ServingMetric {
    /// Unix timestamp in milliseconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// The metric type, e.g. "SENTIMENT" or "MENTIONS".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// The full metric value, including the stats block. For just the scalar, prefer the flat
    /// `value` field below; this nests the scalar at `metricValue.value` (count metrics) or
    /// `metricValue.value.value` (value metrics, e.g. sentiment polarity).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_value: Option<ServingMetricValue>,
    /// The flattened scalar reading for this point: the polarity for a `sentiment` metric, the
    /// count for `mentions`. Populated on the wire, so prefer it over walking `metricValue`.
    /// Absent when the point has no reading (treat as "no reading", not `0`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Distribution data returned by the v2 distribution endpoint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricDistribution {
    /// The metric queried.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// The dimension the metric is broken down by, e.g. "source".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension: Option<String>,
    /// Dimension value to a number whose meaning `valueType` gives. Empty when there is no data.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub distribution: std::collections::HashMap<String, f64>,
    /// `"SHARE_PERCENT"` for a count metric (mentions, creators): each value is a percentage share
    /// of the total, summing to about 100. `"MEAN"` for a value metric (sentiment): each value is
    /// the mean reading on the metric's own scale, never a share.
    ///
    /// Known values: `"SHARE_PERCENT"`, `"MEAN"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_type: Option<String>,
    /// When the distribution was computed (epoch milliseconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// Display label of the dimension.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension_display_name: Option<String>,
    /// Granularity of the underlying data.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub granularity: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One dimension a metric can be broken down by, as listed by `entity_metrics().slices()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricSlice {
    /// The metric the slice applies to.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// Dimension key, e.g. `"source"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension: Option<String>,
    /// The dimension's values present in the data.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub values: Vec<String>,
    /// Human-readable label for the dimension.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.entity_metrics().mean_by()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricMeanByOptions {
    /// Start of the window (epoch milliseconds). Omit both for the API's default, the last 7 days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<i64>,
    /// End of the window (epoch milliseconds). Defaults to now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    /// `"mentions"` weights each day's reading by that day's mention count, so each mention counts
    /// once instead of each day. Sentiment only; values with fewer than 10 mentions in the window
    /// are left out. Omit it for the plain mean, where each day counts once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighting: Option<String>,
}

impl MetricMeanByOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `startTime`.
    pub fn start_time(mut self, value: i64) -> Self {
        self.start_time = Some(value);
        self
    }

    /// Sets `endTime`.
    pub fn end_time(mut self, value: i64) -> Self {
        self.end_time = Some(value);
        self
    }

    /// Sets `weighting`.
    pub fn weighting(mut self, value: impl Into<String>) -> Self {
        self.weighting = Some(value.into());
        self
    }
}

/// One day inside a [`MetricBaselineWeek`].
///
/// `baseline_value` is a mean over the metric rows stored for that day, breakdown rows included,
/// so it is not in the unit of `entity_metrics().metrics()` (see [`MetricBaselineWeek`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricBaselineDay {
    /// The day, `"MONDAY"` through `"SUNDAY"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_of_week: Option<String>,
    /// Mean of the stored rows for that day, in the row unit, not the daily series' unit.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_value: Option<f64>,
    /// Number of stored rows behind `baseline_value` (rows, not days).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_points: Option<i64>,
    /// `true` when enough data stands behind the value to read it as a baseline: at least 3
    /// stored rows for a historical baseline, enough contributing peers for a peer baseline.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_reliable_data: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One week of a [`MetricBaseline`].
///
/// Units: `average_value` and each day's `baseline_value` are plain means over the metric rows
/// stored for the entity in that week or on that day, breakdown rows (per source and so on)
/// included. They are not in the unit of `entity_metrics().metrics()`: for `"mentions"` they
/// typically sit several to more than ten times below the daily counts. To judge whether a day is
/// unusual, compare it with the metric's own trailing daily values, such as the 30-day median from
/// `metrics()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricBaselineWeek {
    /// ISO week label, e.g. `"2026-W50"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week_of: Option<String>,
    /// Mean of the week's stored rows, in the row unit described above.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_value: Option<f64>,
    /// Number of stored rows behind `average_value` (rows, not days).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_points: Option<i64>,
    /// Start of the week (epoch milliseconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week_start_timestamp: Option<i64>,
    /// Per-day breakdown within the week, only the days that have rows.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub daily_data: Vec<MetricBaselineDay>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One baseline series: the entity against its own past, or against comparable entities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricBaseline {
    /// The metric the baseline was computed for.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// `"HISTORICAL_WEEKLY"` (the entity's own past) or `"PEER_WEEKLY"` (its peers).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_type: Option<String>,
    /// Peer group behind a `"PEER_WEEKLY"` baseline; `None` on `"HISTORICAL_WEEKLY"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub peer_group: Option<String>,
    /// Weekly points, oldest first.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub weekly_data: Vec<MetricBaselineWeek>,
    /// When the baseline was last recomputed (epoch milliseconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.entity_metrics().baselines()`: weekly baselines for one entity's metric.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricBaselines {
    /// The metric queried, as given.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// The baseline types this response carries, a key of `baselines` each; empty when none has
    /// been computed.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub available_baselines: Vec<String>,
    /// The baseline to show first: `"HISTORICAL_WEEKLY"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_baseline: Option<String>,
    /// A display hint for charts: whether to draw the baseline without the reader asking.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_by_default: Option<bool>,
    /// Baseline type to baseline. A type is absent when no baseline has been computed for it yet.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub baselines: std::collections::HashMap<String, MetricBaseline>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
