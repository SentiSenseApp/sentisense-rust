//! Insider trading from SEC Form 4 filings.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Part of [`InsiderActivityResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InsiderActivitySummary {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `companyName` value.
    pub company_name: String,
    /// The API's `tradeCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub trade_count: i64,
    /// The API's `insiderCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub insider_count: i64,
    /// The API's `totalShares` value.
    pub total_shares: f64,
    /// The API's `totalValue` value.
    pub total_value: f64,
    /// The API's `latestDate` value.
    pub latest_date: String,
    /// The API's `latestInsider` value.
    pub latest_insider: String,
    /// The API's `latestTitle` value.
    pub latest_title: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.insider().activity()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InsiderActivityResponse {
    /// The API's `buys` value.
    pub buys: Vec<InsiderActivitySummary>,
    /// The API's `sells` value.
    pub sells: Vec<InsiderActivitySummary>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.insider().trades()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InsiderTrade {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `companyName` value.
    pub company_name: String,
    /// The API's `insiderName` value.
    pub insider_name: String,
    /// The API's `insiderTitle` value.
    pub insider_title: String,
    ///
    /// Known values: `"OFFICER"`, `"DIRECTOR"`, `"TEN_PCT_OWNER"`, `"OTHER"`.
    pub insider_relation: String,
    /// The API's `officer` value.
    pub officer: bool,
    /// The API's `director` value.
    pub director: bool,
    /// The API's `tenPctOwner` value.
    pub ten_pct_owner: bool,
    /// The API's `transactionDate` value.
    pub transaction_date: String,
    /// The API's `filedDate` value.
    pub filed_date: String,
    /// The API's `transactionCode` value.
    pub transaction_code: String,
    ///
    /// Known values: `"BUY"`, `"SELL"`, `"EXERCISE"`, `"AWARD"`, `"GIFT"`, `"OTHER"`.
    pub transaction_type: String,
    /// The API's `securityTitle` value.
    pub security_title: String,
    /// The security the row was filed in when it is not the US listing `ticker` names (e.g. "Common Shares (2330.TW)"); null on the ordinary case, and when set `pricePerShare` is null because the filed price is per foreign ordinary share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_basis: Option<String>,
    /// The API's `sharesTransacted` value.
    pub shares_transacted: f64,
    /// The API's `pricePerShare` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_per_share: Option<f64>,
    /// The API's `totalValue` value.
    pub total_value: f64,
    /// The API's `sharesOwnedAfter` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_owned_after: Option<f64>,
    /// The API's `directOwnership` value.
    pub direct_ownership: bool,
    /// True only when the trade was under a confirmed Rule 10b5-1 pre-planned trading plan.
    pub rule10b51: bool,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.insider().cluster_buys()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ClusterBuy {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The API's `companyName` value.
    pub company_name: String,
    /// The API's `insiderCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub insider_count: i64,
    /// The API's `tradeCount` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub trade_count: i64,
    /// The API's `totalShares` value.
    pub total_shares: f64,
    /// The API's `totalValue` value.
    pub total_value: f64,
    /// The API's `firstBuyDate` value.
    pub first_buy_date: String,
    /// The API's `lastBuyDate` value.
    pub last_buy_date: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.insider().activity()`, `client.insider().cluster_buys()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetInsiderOptions {
    /// Number of days to look back (1–365). Defaults to 90.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
}

impl GetInsiderOptions {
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

/// Options for `client.insider().trades()`, which can cap its rows on top of the shared lookback window.
///
/// Rows come newest first. Omitting `limit` returns every row in the window, exactly as before.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetInsiderTradesOptions {
    /// Number of days to look back (1–365). Defaults to 90.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
    /// Rows to return, newest first, from the same `lookbackDays` window. With it, `totalCount`
    /// on the envelope is the number of rows in the whole window, on every tier including PRO.
    /// Must be >= 1; the server rejects 0 or negative with HTTP 400 (`invalid_limit`) and caps
    /// anything above 1000 at 1000. A free preview still shows at most 5 rows. Omit for every
    /// row in the window.
    ///
    /// An older server ignores it and returns every row in the window, with no `totalCount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetInsiderTradesOptions {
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
}
