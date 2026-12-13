//! Company KPI time series from earnings filings.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// One period value in a KPI time series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct KpiDataPoint {
    /// e.g. "Q2 FY2026"
    pub period: String,
    /// ISO date, e.g. "2025-12-27"
    pub date: String,
    /// The API's `value` value.
    pub value: f64,
    /// Preliminary flag; often null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_estimate: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A single KPI time series for a company.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct KpiSeries {
    /// Stable per-ticker identifier, e.g. "iphone_revenue".
    pub id: String,
    /// Human-readable name, e.g. "iPhone Revenue".
    pub name: String,
    /// Logical category, e.g. "product_revenue", "segment_revenue".
    pub category: String,
    /// Unit of measurement, e.g. "USD".
    pub unit: String,
    /// Display hint, e.g. "currency_abbreviated".
    pub display_format: String,
    /// Default chart type, e.g. "bar" or "line".
    pub chart_type: String,
    /// Time-series data points.
    pub values: Vec<KpiDataPoint>,
    /// Citation for the source filing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    /// Set when the company has stopped reporting this metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discontinued: Option<bool>,
    /// Optional human-readable note about discontinuation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discontinued_note: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Full KPI payload for a company. Returned by `client.stocks().kpis()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CompanyKpisData {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `companyName` value.
    pub company_name: String,
    /// The API's `cik` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cik: Option<String>,
    /// The API's `lastUpdated` value.
    pub last_updated: String,
    /// The API's `kpis` value.
    pub kpis: Vec<KpiSeries>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Lightweight coverage entry. Returned by `client.stocks().list_kpi_coverage()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct KpiCoverageEntry {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `companyName` value.
    pub company_name: String,
    /// The API's `lastUpdated` value.
    pub last_updated: String,
    /// The API's `kpiCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub kpi_count: i64,
    /// `true` for the sample companies, whose full data a FREE key can read. Absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_company: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Coverage listing envelope: count + list of covered tickers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct KpiCoverageResponse {
    /// The API's `count` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub count: i64,
    /// The API's `tickers` value.
    pub tickers: Vec<KpiCoverageEntry>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Lightweight KPI metadata tuple. Returned by `client.stocks().kpi_types()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct KpiTypeEntry {
    /// The API's `id` value.
    pub id: String,
    /// The API's `name` value.
    pub name: String,
    /// The API's `category` value.
    pub category: String,
    /// The API's `chartType` value.
    pub chart_type: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
