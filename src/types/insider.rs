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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `companyName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The API's `tradeCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_count: Option<i64>,
    /// The API's `insiderCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insider_count: Option<i64>,
    /// The API's `totalShares` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_shares: Option<i64>,
    /// The API's `totalValue` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_value: Option<i64>,
    /// The API's `latestDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_date: Option<String>,
    /// The API's `latestInsider` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_insider: Option<String>,
    /// The API's `latestTitle` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_title: Option<String>,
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
    #[serde(default, deserialize_with = "crate::de::field")]
    pub buys: Vec<InsiderActivitySummary>,
    /// The API's `sells` value.
    #[serde(default, deserialize_with = "crate::de::field")]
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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `companyName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The API's `insiderName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insider_name: Option<String>,
    /// The API's `insiderTitle` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insider_title: Option<String>,
    ///
    /// Known values: `"OFFICER"`, `"DIRECTOR"`, `"TEN_PCT_OWNER"`, `"OTHER"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insider_relation: Option<String>,
    /// The API's `officer` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub officer: Option<bool>,
    /// The API's `director` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub director: Option<bool>,
    /// The API's `tenPctOwner` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ten_pct_owner: Option<bool>,
    /// The API's `transactionDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_date: Option<String>,
    /// The API's `filedDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filed_date: Option<String>,
    /// The API's `transactionCode` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_code: Option<String>,
    ///
    /// Known values: `"BUY"`, `"SELL"`, `"EXERCISE"`, `"AWARD"`, `"GIFT"`, `"OTHER"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<String>,
    /// The API's `securityTitle` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_title: Option<String>,
    /// The security the row was filed in when it is not the US listing `ticker` names (e.g. "Common Shares (2330.TW)"); null on the ordinary case, and when set `pricePerShare` is null because the filed price is per foreign ordinary share.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_basis: Option<String>,
    /// The API's `sharesTransacted` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_transacted: Option<i64>,
    /// The API's `pricePerShare` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_per_share: Option<f64>,
    /// The API's `totalValue` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_value: Option<i64>,
    /// The API's `sharesOwnedAfter` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_owned_after: Option<i64>,
    /// The API's `directOwnership` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_ownership: Option<bool>,
    /// True only when the trade was under a confirmed Rule 10b5-1 pre-planned trading plan.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule10b51: Option<bool>,
    /// True when a plan (such as an employee stock purchase plan) bought the shares on the
    /// insider's behalf, rather than the insider choosing to buy.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_plan_purchase: Option<bool>,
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
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `companyName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The API's `insiderCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insider_count: Option<i64>,
    /// The API's `tradeCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_count: Option<i64>,
    /// The API's `totalShares` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_shares: Option<i64>,
    /// The API's `totalValue` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_value: Option<i64>,
    /// The API's `firstBuyDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_buy_date: Option<String>,
    /// The API's `lastBuyDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_buy_date: Option<String>,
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
