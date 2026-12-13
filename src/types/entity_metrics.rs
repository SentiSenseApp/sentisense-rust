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
    pub fn start_time(mut self, value: impl Into<i64>) -> Self {
        self.start_time = Some(value.into());
        self
    }

    /// Sets `endTime`.
    pub fn end_time(mut self, value: impl Into<i64>) -> Self {
        self.end_time = Some(value.into());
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
    pub fn start_time(mut self, value: impl Into<i64>) -> Self {
        self.start_time = Some(value.into());
        self
    }

    /// Sets `endTime`.
    pub fn end_time(mut self, value: impl Into<i64>) -> Self {
        self.end_time = Some(value.into());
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
    pub value: serde_json::Value,
    /// The API's `type` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The API's `valueType` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_type: Option<String>,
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
    #[serde(deserialize_with = "crate::de::i64")]
    pub timestamp: i64,
    /// The metric type, e.g. "SENTIMENT" or "MENTIONS".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// The full metric value, including the stats block. For just the scalar, prefer the flat
    /// `value` field below; this nests the scalar at `metricValue.value` (count metrics) or
    /// `metricValue.value.value` (value metrics, e.g. sentiment polarity).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_value: Option<ServingMetricValue>,
    /// The flattened scalar reading for this point: the polarity for a `sentiment` metric, the
    /// count for `mentions`. Populated on the wire, so prefer it over walking `metricValue`.
    /// Absent when the point has no reading (treat as "no reading", not `0`).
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// The dimension the metric is broken down by, e.g. "source".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension: Option<String>,
    /// Dimension value to a number whose meaning `valueType` gives. Empty when there is no data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distribution: Option<std::collections::HashMap<String, f64>>,
    /// `"SHARE_PERCENT"` for a count metric (mentions, creators): each value is a percentage share
    /// of the total, summing to about 100. `"MEAN"` for a value metric (sentiment): each value is
    /// the mean reading on the metric's own scale, never a share.
    ///
    /// Known values: `"SHARE_PERCENT"`, `"MEAN"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_type: Option<String>,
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
    pub metric_type: String,
    /// Dimension key, e.g. `"source"`.
    pub dimension: String,
    /// The dimension's values present in the data.
    pub values: Vec<String>,
    /// Human-readable label for the dimension.
    pub display_name: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
