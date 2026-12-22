//! Calendars, including the earnings calendar.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// One calendar on `calendar().list()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CalendarListing {
    /// The calendar's type, e.g. `"earnings"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Its API path, e.g. `"/api/v1/calendar/earnings"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// What the calendar holds, in one line.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The calendars the API serves, returned by `calendar().list()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CalendarListResponse {
    /// The API's `calendars` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub calendars: Vec<CalendarListing>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EarningsCalendarResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsEvent {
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
    /// Report date, ISO calendar day "YYYY-MM-DD".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earnings_date: Option<String>,
    /// Session timing.
    ///
    /// Known values: `"before_open"`, `"after_close"`, `"during_market"`, `"unknown"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earnings_time: Option<String>,
    /// Start of the earnings conference call as the company's own announcement states it: an ISO 8601
    /// date-time with the UTC offset, e.g. "2026-11-19T10:00:00-05:00". It is an ISO string, not epoch
    /// seconds (an exception to the usual timestamp convention). It can fall on the day after
    /// `earningsDate` (a release after the close, a call the next morning). Null when the row is not
    /// confirmed, the announcement gives no time, or the company holds no call. Never derived from
    /// `earningsTime`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_time: Option<String>,
    /// The https link the company's announcement gives for the call's webcast; null when it gives
    /// none. Some links need a free registration, and some go live only shortly before the call.
    /// Filled only on confirmed rows.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webcast_url: Option<String>,
    /// Fiscal period label (e.g. "Q2 2026"), nullable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_quarter: Option<String>,
    /// Whether the company has confirmed the date (vs. estimated/projected).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed: Option<bool>,
    /// Consensus EPS estimate, nullable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_eps: Option<f64>,
    /// Consensus revenue estimate, nullable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_revenue: Option<f64>,
    /// Reported EPS; null until the company reports.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_eps: Option<f64>,
    /// Reported revenue; null until the company reports.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_revenue: Option<f64>,
    /// EPS surprise in percent, (actual - estimate) / abs(estimate) * 100; null if either side is missing or the estimate is 0.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_surprise_pct: Option<f64>,
    /// Revenue surprise in percent, same formula as epsSurprisePct.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_surprise_pct: Option<f64>,
    /// Basis of actualEps against the company's filed GAAP EPS for the quarter; null until the company reports.
    ///
    /// Known values: `"gaap"`, `"adjusted"`, `"unknown"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_basis: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`EarningsCalendarResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CalendarMeta {
    /// When the snapshot was generated, epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<i64>,
    /// First day covered, ISO "YYYY-MM-DD".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_start: Option<String>,
    /// Last day covered, ISO "YYYY-MM-DD".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_end: Option<String>,
    /// Number of events in this response.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Always "sentisense".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.calendar().earnings()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsCalendarResponse {
    /// The API's `earnings` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub earnings: Vec<EarningsEvent>,
    /// The API's `metadata` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<CalendarMeta>,
    /// On a request with `ticker` only: the most recent qualifying report for that ticker on or
    /// before today (US Eastern business date), independent of `earnings` and of the `week`,
    /// `from`, `to`, `confirmed` and `time` filters. A row dated today qualifies only once
    /// `actualEps` or `actualRevenue` is in. Free and PRO get the same row. Absent when no row
    /// qualifies, when the lookup is briefly unavailable, and on market-wide requests. Reports stay
    /// available while they remain in the calendar snapshot, about 90 days.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_reported: Option<EarningsEvent>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.calendar().earnings()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetEarningsCalendarOptions {
    /// Filter to a single ticker.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Shorthand window, by the US Eastern date: "this" (the current Monday-to-Sunday week),
    /// "next" (the seven days after it) or "last" (the seven days before it).
    ///
    /// Known values: `"this"`, `"next"`, `"last"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week: Option<String>,
    /// Inclusive lower date bound, ISO "YYYY-MM-DD". Overrides `week`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Inclusive upper date bound, ISO "YYYY-MM-DD".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Two-sided. `true` returns only company-confirmed dates, `false` returns only
    /// the still-estimated ones. Omit it to get both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed: Option<bool>,
    /// Session filter.
    ///
    /// Known values: `"before_open"`, `"after_close"`, `"during_market"`, `"unknown"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
}

impl GetEarningsCalendarOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `ticker`.
    pub fn ticker(mut self, value: impl Into<String>) -> Self {
        self.ticker = Some(value.into());
        self
    }

    /// Sets `week`.
    pub fn week(mut self, value: impl Into<String>) -> Self {
        self.week = Some(value.into());
        self
    }

    /// Sets `from`.
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// Sets `to`.
    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Sets `confirmed`.
    pub fn confirmed(mut self, value: impl Into<bool>) -> Self {
        self.confirmed = Some(value.into());
        self
    }

    /// Sets `time`.
    pub fn time(mut self, value: impl Into<String>) -> Self {
        self.time = Some(value.into());
        self
    }
}
