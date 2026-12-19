//! Consumer Pulse responses and request options.

use super::UpgradeHint;
use serde::{Deserialize, Serialize};

/// Coverage and tier information for this request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseMeta {
    /// Tier.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
    /// Entities omitted because they have no public slug.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub omitted: Option<i64>,
    /// Maximum distinct entities allowed by the plan.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_ids: Option<i64>,
    /// Matching rows before applying the requested limit.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eligible_count: Option<i64>,
    /// Tracked products before any row cap.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_count: Option<i64>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Company attached to a product or a company attention reading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseCompany {
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Listing coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_coverage: Option<String>,
    /// Exchange and symbol for a public company outside price coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Links to other attention readings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseLinks {
    /// Social.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A spike or fade in attention.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseAnomaly {
    /// Whether attention showed a spike or a fade.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Start of the current run.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// Signed robust z-score of the first driver.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zscore: Option<f64>,
    /// Drivers.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub drivers: Vec<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Amount of usable history and the number of contributing drivers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseConfidence {
    /// Score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// History days.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history_days: Option<i64>,
    /// Driver count.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver_count: Option<i64>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Freshness and readiness of the underlying observations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseCoverage {
    /// Status.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Observed through.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed_through: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Means per observed day for the current and baseline windows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulsePerDay {
    /// Current.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<f64>,
    /// Baseline.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline: Option<f64>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One source that contributed to the change in attention.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseContributor {
    /// Driver.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    /// Percentage change relative to the comparison period: 12.0 means 12 percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Window averages for mentions or reviews.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_day: Option<PulsePerDay>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// How attention moved and which sources contributed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseAttention {
    /// Trend.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trend: Option<String>,
    /// Mean percentage change across contributing categories: 12.0 means 12 percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Anomaly.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anomaly: Option<PulseAnomaly>,
    /// Confidence.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<PulseConfidence>,
    /// Drivers.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub drivers: Vec<String>,
    /// Strength by driver, when measured.
    #[serde(default, deserialize_with = "crate::de::map_i64")]
    pub driver_levels: std::collections::HashMap<String, i64>,
    /// Contributors.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub contributors: Vec<PulseContributor>,
    /// Coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<PulseCoverage>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One ranked product or company. Read `kind` to distinguish the two.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseTrendingRow {
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The type of the ranked result, `product` or `company`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Company.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<PulseCompany>,
    /// Attention.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention: Option<PulseAttention>,
    /// Links.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<PulseLinks>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Trending products or companies in the requested window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseTrending {
    /// Date of the latest included observation.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Comparison window actually served.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// The type of the ranked result, `product` or `company`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Rows.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub rows: Vec<PulseTrendingRow>,
    /// Meta.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<PulseMeta>,
    /// True when the plan reduced the answer.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub is_preview: bool,
    /// Reason for a reduced response, when supplied.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_reason: Option<String>,
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// How to unlock the full response.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// Full ranked list size when the plan limits the response.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The official post with the most interactions that week.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseTopPost {
    /// Url.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Publication time in epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<i64>,
    /// Interactions.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interactions: Option<i64>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Weekly activity on an official account, when available. Beta: the API may stop sending
/// it without notice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseOfficialPosts {
    /// Status.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Inclusive start of the week in epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week_start: Option<i64>,
    /// Exclusive end of the week in epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week_end: Option<i64>,
    /// Posts.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posts: Option<i64>,
    /// Interactions.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interactions: Option<i64>,
    /// Percentage change relative to the comparison period: 12.0 means 12 percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Top post.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_post: Option<PulseTopPost>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Change in one account metric and optional normalized daily observations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulsePlatform {
    /// Platform.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// Metric.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric: Option<String>,
    /// Percentage change relative to the comparison period: 12.0 means 12 percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Date and normalized value pairs, with the baseline mean set to 100.
    #[serde(default, deserialize_with = "crate::de::optional_list")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<Vec<(String, f64)>>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Social attention and platform readings for one product.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseSocialProduct {
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Attention.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention: Option<PulseAttention>,
    /// Platforms.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub platforms: Vec<PulsePlatform>,
    /// Official posts.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub official_posts: Option<PulseOfficialPosts>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An account measurement and its change from the comparison window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseAccountMetric {
    /// Metric.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric: Option<String>,
    /// Value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Percentage change relative to the comparison period: 12.0 means 12 percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An account owned by the company.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseAccount {
    /// Platform.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// Handle.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// Date of the latest included observation.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Metrics.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub metrics: Vec<PulseAccountMetric>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Attention to a company and its products, with account activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseCompanySocial {
    /// Company.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<PulseCompany>,
    /// Date of the latest included observation.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Comparison window actually served.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// Attention.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention: Option<PulseAttention>,
    /// Products.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub products: Vec<PulseSocialProduct>,
    /// Accounts.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub accounts: Vec<PulseAccount>,
    /// Links.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<PulseLinks>,
    /// Meta.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<PulseMeta>,
    /// Official posts.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub official_posts: Option<PulseOfficialPosts>,
    /// True when the plan reduced the answer.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub is_preview: bool,
    /// Reason for a reduced response, when supplied.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_reason: Option<String>,
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// How to unlock the full response.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// True if a sample company unlocked a full response on a free key.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_company: Option<bool>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Mentions, reviews and sentiment for a product or another tracked entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseEntityRow {
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Entity type.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Parent ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_ticker: Option<String>,
    /// Listing coverage of the parent company.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_listing_coverage: Option<String>,
    /// Exchange and symbol for a public parent outside price coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_listing: Option<String>,
    /// Daily mention counts, oldest first.
    #[serde(default, deserialize_with = "crate::de::series")]
    pub mentions_daily: Vec<f64>,
    /// Mentions over the last seven days.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions7d: Option<f64>,
    /// Mentions in the preceding seven days.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions_prior7d: Option<f64>,
    /// Week-over-week change in mentions as a fraction, not a percent: 1.27 means 127
    /// percent. `None` without a comparable prior week.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wow: Option<f64>,
    /// New reviews over the last seven days.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_review_count7d: Option<i64>,
    /// App rating.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_rating: Option<f64>,
    /// Sentiment.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment: Option<f64>,
    /// Shift in sentiment over about a week.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment_delta7d: Option<f64>,
    /// Whether attention grew while the parent stock stayed in a narrow price band.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unpriced_attention: Option<bool>,
    /// Description.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Attention readings for the requested entities, in request order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseEntities {
    /// Snapshot timestamp in UTC.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Number of days actually served.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_days: Option<i64>,
    /// Meta.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<PulseMeta>,
    /// Rows.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub rows: Vec<PulseEntityRow>,
    /// True when the plan reduced the answer.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub is_preview: bool,
    /// Reason for a reduced response, when supplied.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_reason: Option<String>,
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// How to unlock the full response.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A product whose attention grew while the parent stock price stayed in a narrow band.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseUnpricedAttention {
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Last date this product was flagged.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flagged_on: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Products associated with one stock and their attention readings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseStockProducts {
    /// Snapshot timestamp in UTC.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Number of days actually served.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_days: Option<i64>,
    /// Seven-day return of the parent stock as a fraction, not a percent: -0.024 means
    /// -2.4 percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_change7d: Option<f64>,
    /// Meta.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<PulseMeta>,
    /// Products with increased attention and a quiet stock price.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub unpriced_attention: Vec<PulseUnpricedAttention>,
    /// Products.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub products: Vec<PulseEntityRow>,
    /// True when the plan reduced the answer.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub is_preview: bool,
    /// Reason for a reduced response, when supplied.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_reason: Option<String>,
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// How to unlock the full response.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// True if a sample company unlocked a full response on a free key.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_company: Option<bool>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One recently discovered product or company.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseDiscoveryRow {
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Type of discovery, product or company.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<String>,
    /// Curation status, such as `under_review` or `tracked`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Discovery date in YYYY-MM-DD format.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discovered_on: Option<String>,
    /// Confidence.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// Mention count.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_count: Option<i64>,
    /// Number of documents mentioning this name.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distinct_doc_count: Option<i64>,
    /// How the product was associated with its maker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grounding_tier: Option<String>,
    /// Parent name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_name: Option<String>,
    /// Parent ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_ticker: Option<String>,
    /// Listing coverage of the parent company.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_listing_coverage: Option<String>,
    /// Exchange and symbol for a public parent outside price coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_listing: Option<String>,
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Recently discovered products and companies, newest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseDiscoveries {
    /// Snapshot timestamp in UTC.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Meta.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<PulseMeta>,
    /// Rows.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub rows: Vec<PulseDiscoveryRow>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.pulse().trending()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseTrendingOptions {
    /// Comparison window, `7d` or `30d` (default `7d`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// Rank `product` (default) or `company` rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Ranked rows to request, 1 to 60 (default 20).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl PulseTrendingOptions {
    /// Leave every parameter unset to use the API defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Comparison window, `7d` or `30d` (default `7d`).
    pub fn window(mut self, value: impl Into<String>) -> Self {
        self.window = Some(value.into());
        self
    }

    /// Rank `product` (default) or `company` rows.
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    /// Ranked rows to request, 1 to 60 (default 20).
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.pulse().company_social()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseCompanySocialOptions {
    /// Comparison window, `7d` or `30d` (default `7d`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// Request daily platform series when available. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<bool>,
}

impl PulseCompanySocialOptions {
    /// Leave every parameter unset to use the API defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Comparison window, `7d` or `30d` (default `7d`).
    pub fn window(mut self, value: impl Into<String>) -> Self {
        self.window = Some(value.into());
        self
    }

    /// Request daily platform series when available. Defaults to false.
    pub fn series(mut self, value: impl Into<bool>) -> Self {
        self.series = Some(value.into());
        self
    }
}

/// Options for `client.pulse().entities()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseEntitiesOptions {
    /// Mention window in days. The API defaults to 30 and applies plan limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
}

impl PulseEntitiesOptions {
    /// Leave every parameter unset to use the API defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Mention window in days. The API defaults to 30 and applies plan limits.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }
}

/// Options for `client.pulse().stock_products()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseStockProductsOptions {
    /// Mention window in days. The API defaults to 30 and applies plan limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
}

impl PulseStockProductsOptions {
    /// Leave every parameter unset to use the API defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Mention window in days. The API defaults to 30 and applies plan limits.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }
}

/// Options for `client.pulse().discoveries()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PulseDiscoveriesOptions {
    /// Discoveries to request, 1 to 20 (default 20).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl PulseDiscoveriesOptions {
    /// Leave every parameter unset to use the API defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Discoveries to request, 1 to 20 (default 20).
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}
