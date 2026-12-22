//! AI-generated insights.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// A single AI-generated trading insight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Insight {
    /// Category of the signal (e.g., `"insider_buy_signal"`, `"institutional_position_change"`, `"volume_anomaly_high"`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_type: Option<String>,
    /// Full AI-generated description of the signal.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_text: Option<String>,
    /// Model confidence score (0.0–1.0).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// Signal priority: `"low"`, `"medium"`, or `"high"`.
    ///
    /// Known values: `"low"`, `"medium"`, `"high"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urgency: Option<String>,
    /// When this insight was generated (epoch seconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<i64>,
    /// Source document references (may be null).
    #[serde(default, deserialize_with = "crate::de::field")]
    pub doc_refs: Vec<InsightDocRef>,
    /// JSON string with additional signal metadata (may be null).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<String>,
    /// Stable id of the insight, for telling repeats apart.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_id: Option<String>,
    /// The ticker the insight is about. `null` for a market-wide insight.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// `"SENTIMENT"`, `"TRENDING"`, `"TECHNICAL"`, `"FUNDAMENTAL"` or `"PERSONALIZED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A source document behind an insight, in `Insight`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InsightDocRef {
    /// Link to the document.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// What it is, such as `"News"`, `"X"`, `"Reddit"` or `"YouTube"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.insights().stock()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetInsightsOptions {
    /// Filter by urgency level: `"low"`, `"medium"`, or `"high"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urgency: Option<String>,
    /// Filter by insight type (e.g., `"insider_buy_signal"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_type: Option<String>,
}

impl GetInsightsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `urgency`.
    pub fn urgency(mut self, value: impl Into<String>) -> Self {
        self.urgency = Some(value.into());
        self
    }

    /// Sets `insightType`.
    pub fn insight_type(mut self, value: impl Into<String>) -> Self {
        self.insight_type = Some(value.into());
        self
    }
}

/// Options for `client.insights().stock_range()`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetStockInsightsRangeOptions {
    /// The API's `startDate` value.
    pub start_date: String,
    /// The API's `endDate` value.
    pub end_date: String,
    ///
    /// Known values: `"low"`, `"medium"`, `"high"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urgency: Option<String>,
    /// The API's `insightType` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_type: Option<String>,
}

impl GetStockInsightsRangeOptions {
    /// A value with the required `startDate`, `endDate` set and every optional field unset.
    pub fn new(start_date: impl Into<String>, end_date: impl Into<String>) -> Self {
        Self {
            start_date: start_date.into(),
            end_date: end_date.into(),
            urgency: None,
            insight_type: None,
        }
    }

    /// Sets `urgency`.
    pub fn urgency(mut self, value: impl Into<String>) -> Self {
        self.urgency = Some(value.into());
        self
    }

    /// Sets `insightType`.
    pub fn insight_type(mut self, value: impl Into<String>) -> Self {
        self.insight_type = Some(value.into());
        self
    }
}

/// Options for `client.insights().latest()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetLatestInsightsOptions {
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    ///
    /// Known values: `"low"`, `"medium"`, `"high"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urgency: Option<String>,
}

impl GetLatestInsightsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `urgency`.
    pub fn urgency(mut self, value: impl Into<String>) -> Self {
        self.urgency = Some(value.into());
        self
    }
}

/// Options for `client.insights().user()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetUserInsightsOptions {
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The API's `category` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

impl GetUserInsightsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `category`.
    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }
}
