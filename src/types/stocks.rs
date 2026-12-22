//! Stock prices, quotes, profiles, fundamentals, charts and KPIs.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Returned by `client.stocks().price()`, `client.stocks().prices()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockPrice {
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Regular-session price, delayed 15 minutes. During RTH: the most recent regular-session value. Otherwise: most recent RTH close.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `change` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// The API's `changePercent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// The API's `previousClose` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_close: Option<f64>,
    /// Regular-session volume.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// Unix timestamp in milliseconds of when this response was served. Not the age of the price: it tracks the current clock regardless of how old the value is.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// Unix timestamp in milliseconds of the market data behind `currentPrice`. Read this for
    /// freshness rather than `timestamp`. Absent outside regular hours, and whenever the upstream
    /// data carries no time of its own, so treat an absent value as unknown age, not as fresh.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_as_of: Option<i64>,
    /// When the server's cached price expires, in Unix epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_epoch_second: Option<i64>,
    /// Extended-hours view (pre-market or after-hours). Null/absent during RTH, overnight, and weekends.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_hours: Option<ExtendedHoursInfo>,
    /// Listing lifecycle. Absent for an ordinarily listed stock, which is almost every ticker.
    ///
    /// `"DELISTED"` means the company no longer trades publicly and EVERY price field above is
    /// frozen at the last trade before `delistedDate`. It is not a live price, so do not
    /// render `changePercent` as a market move.
    ///
    /// `"PENDING_DELISTING"` means a merger or take-private is scheduled but the stock still
    /// trades normally, so the figures above ARE current. Treat it as informational, never as a
    /// data-quality warning.
    ///
    /// Known values: `"DELISTED"`, `"PENDING_DELISTING"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_status: Option<String>,
    /// ISO date (YYYY-MM-DD) trading stopped. Absent unless `listingStatus` is `DELISTED`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delisted_date: Option<String>,
    /// Why it delisted. Absent unless `listingStatus` is `DELISTED`.
    ///
    /// Known values: `"acquired"`, `"take_private"`, `"bankruptcy"`, `"exchange_rule"`, `"merged"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delisting_reason: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Extended-hours session view embedded in price / quote responses when the snapshot sees
/// pre-market (04:00–09:30 ET) or after-hours (16:00–20:00 ET) activity. `change` and
/// `changePercent` are computed by the server vs the regular-session `currentPrice`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ExtendedHoursInfo {
    ///
    /// Known values: `"pre"`, `"post"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The API's `price` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// The API's `change` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// The API's `changePercent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Aggregate quote snapshot from GET /api/v1/stocks/{ticker}/quote.
///
/// The API leaves a field with no value out of the body rather than sending `null`, so the
/// optional fields below are absent, not null, when there is nothing to report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockQuote {
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Regular-session price, delayed 15 minutes. During RTH: the most recent regular-session value. Otherwise: most recent RTH close.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `change` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// The API's `changePercent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// Session volume. Absent when the API has no volume for the symbol.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// The API's `open` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<f64>,
    /// The API's `dayHigh` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_high: Option<f64>,
    /// The API's `dayLow` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_low: Option<f64>,
    /// The API's `previousClose` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_close: Option<f64>,
    /// 52-week high. Absent when unavailable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week52_high: Option<f64>,
    /// 52-week low. Absent when unavailable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week52_low: Option<f64>,
    /// Market capitalization in US dollars. Absent when unknown, as on a fund's stock quote.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<f64>,
    /// Trailing P/E. Absent when it is not computed: when trailing EPS is not positive, or for a
    /// foreign filer whose EPS is in a different currency from the price (see `reportedCurrency`).
    /// It is absent whenever it has no value, as on a fund's stock quote.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pe_ratio: Option<f64>,
    /// Trailing-twelve-month EPS, in the currency `reportedCurrency` names, which is not
    /// necessarily US dollars: a foreign filer's EPS is served in its home currency, so do not
    /// compare it with the dollar price without converting. Absent when unavailable, as on a fund's
    /// stock quote.
    #[serde(rename = "epsTTM", default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_ttm: Option<f64>,
    /// Trailing dividend yield as a fraction, not as percentage points: 0.031 is a 3.1% yield.
    /// This differs from `StockQuote.changePercent`, which is already in percentage points.
    /// Absent for a stock that pays no dividend.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dividend_yield: Option<f64>,
    /// 200-day simple moving average of daily closes. Absent when fewer than 200 trading days of history exist.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moving_average200_day: Option<f64>,
    /// Currency the issuer reports its financials in ("USD", "TWD", "JPY", ...). Absent when
    /// the currency is unknown, which is not the same as implicitly USD. Same field and same
    /// meaning as `Fundamentals.reportedCurrency`.
    ///
    /// Price fields on this response are always in the listing currency of the quoted symbol,
    /// so on an ADR filing in a home currency the price and the per-share statement figures are
    /// in different units. In that case `peRatio`, which would divide one by the other, is omitted
    /// rather than computed, so treat it as possibly absent, not zero. `epsTTM` is still served, in
    /// the currency named here.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_currency: Option<String>,
    /// Listing lifecycle. Absent for an ordinarily listed stock, which is almost every ticker.
    ///
    /// `"DELISTED"` means the company no longer trades publicly and EVERY price field above is
    /// frozen at the last trade before `delistedDate`. It is not a live quote, so do not
    /// render `changePercent` as a market move.
    ///
    /// `"PENDING_DELISTING"` means a merger or take-private is scheduled but the stock still
    /// trades and reports normally, so the figures above ARE current. Treat it as informational,
    /// never as a data-quality warning.
    ///
    /// Known values: `"DELISTED"`, `"PENDING_DELISTING"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_status: Option<String>,
    /// ISO date (YYYY-MM-DD) trading stopped. Absent unless `listingStatus` is `DELISTED`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delisted_date: Option<String>,
    /// Why it delisted. Absent unless `listingStatus` is `DELISTED`.
    ///
    /// Known values: `"acquired"`, `"take_private"`, `"bankruptcy"`, `"exchange_rule"`, `"merged"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delisting_reason: Option<String>,
    /// Unix timestamp in milliseconds of when this response was served. Not the age of the price.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// Unix timestamp in milliseconds of the market data behind `currentPrice`. Read this for
    /// freshness rather than `timestamp`. Absent outside regular hours, and whenever the upstream
    /// data carries no time of its own, so treat an absent value as unknown age, not as fresh.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_as_of: Option<i64>,
    /// Extended-hours view (pre-market or after-hours). Null/absent during RTH, overnight, and weekends.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_hours: Option<ExtendedHoursInfo>,
    /// Present when the symbol is a fund covered by the ETF quote: API paths that answer it with
    /// the fund's own fields (AUM, expense ratio, NAV, inception date), such as
    /// `["/api/v1/etfs/SPY/quote"]`. Call `etfs().quote()` for those. Absent for stocks and for
    /// funds the ETF quote does not cover.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub see_instead: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`StockDetail`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockSocialDominance {
    /// The API's `value` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// The API's `rank` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<i64>,
    /// The API's `percentile` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentile: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One separately listed share class of a company, as carried in `shareClasses`
/// on `StockProfile` and on the primary class's `StockDetail` row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ShareClass {
    /// The class's ticker, e.g. `"BRK.A"`.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// `true` for the company's primary class, which is always listed first.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Stock with company name and entity metadata.
///
/// The API names the company in two fields: `simpleName` is the short display name
/// ("Agilent") and `companyName` is the legal name ("Agilent Technologies, Inc.").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockDetail {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Short display name, e.g. "Agilent".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simple_name: Option<String>,
    /// Legal name, e.g. "Agilent Technologies, Inc.".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The API's `kbEntityId` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_entity_id: Option<String>,
    /// The API's `urlSlug` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Brand hex colour. Null for roughly two thirds of the universe.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_color: Option<String>,
    /// The API's `socialDominance` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_dominance: Option<StockSocialDominance>,
    /// Present only on the row of a company whose separately listed classes are tracked
    /// as one company: every class, primary first (the `GOOGL` row lists `GOOGL` then
    /// `GOOG`). Those other classes have no row of their own. Absent on every other row.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub share_classes: Vec<ShareClass>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.stocks().similar()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SimilarStock {
    /// The API's `symbol` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub symbol: String,
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The API's `price` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// The API's `changePercent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One ETF that holds a given stock. Returned by `client.stocks().etfs()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfMembership {
    /// The fund's ticker.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub etf_ticker: String,
    /// The fund's name; the fund ticker when no name is known.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_name: Option<String>,
    /// The stock's weight in the fund as a percentage (0 to 100, so `7.1` means 7.1%). For a
    /// company with several listed share classes (GOOGL and GOOG, BRK.B and BRK.A) it is the
    /// combined weight of all the classes in that fund, and every class returns the same rows.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight_pct: Option<f64>,
    /// ISO date `YYYY-MM-DD` of this fund's holdings file. It is per fund, so rows in one
    /// response can carry different dates. May be absent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of_date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.stocks().images()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockImage {
    /// The API's `iconUrl` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// The API's `logoUrl` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.stocks().descriptions()`, `client.stocks().profile()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockProfile {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `"STOCK"` or `"ETF"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The API's `ceo` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ceo: Option<String>,
    /// The API's `sector` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sector: Option<String>,
    /// The API's `industry` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    /// Country of the market the symbol trades in, not of the headquarters.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Trading currency as a lower-case ISO 4217 code, such as `"usd"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Primary listing venue as an ISO 10383 code: `"XNAS"`, `"XNYS"`, `"ARCX"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_exchange: Option<String>,
    /// Number of employees. Absent when unknown, as for ETFs.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employees: Option<i64>,
    /// First listing day on record, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipo_date: Option<String>,
    /// Company website.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub homepage_url: Option<String>,
    /// Company logo URL. Fetch it with your API key, like the URLs `images` returns.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Square company icon URL, on the same terms as `logoUrl`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// When the profile was last refreshed (epoch seconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<i64>,
    /// The API's `marketCap` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<f64>,
    /// The API's `description` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Listing lifecycle. Absent for an ordinarily listed stock. See `StockPrice.listingStatus`
    /// for what `"DELISTED"` and `"PENDING_DELISTING"` mean for the rest of the payload.
    ///
    /// Known values: `"DELISTED"`, `"PENDING_DELISTING"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_status: Option<String>,
    /// ISO date (YYYY-MM-DD) trading stopped. Absent unless `listingStatus` is `DELISTED`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delisted_date: Option<String>,
    /// Why it delisted. Absent unless `listingStatus` is `DELISTED`.
    ///
    /// Known values: `"acquired"`, `"take_private"`, `"bankruptcy"`, `"exchange_rule"`, `"merged"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delisting_reason: Option<String>,
    /// For a tracked ETF ticker, the curated landscape card image for the fund: the
    /// same value returned by `EtfInfo.imageUrl`. Separate from `logoUrl` and
    /// `iconUrl`, which are square branding marks. Absent when no curated image is
    /// assigned, and for ordinary stocks.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// ETF only: the fund issuer, such as `"iShares"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_issuer: Option<String>,
    /// ETF only: the index or strategy the fund tracks.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_tracked_index: Option<String>,
    /// ETF only: `"Equity"`, `"Bond"` or `"Commodity"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_asset_class: Option<String>,
    /// ETF only: assets under management in whole US dollars.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_aum: Option<i64>,
    /// ETF only: listing exchange by name, such as `"NYSE Arca"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_exchange: Option<String>,
    /// ETF only: date of the fund's holdings, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_holdings_as_of_date: Option<String>,
    /// Every separately listed class of a multi-class company, primary first: `GOOGL`
    /// then `GOOG`, `BRK.B` then `BRK.A`, `ZG` then `Z`. The same whichever class you
    /// request. Absent for a single-class company and for ETFs.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub share_classes: Vec<ShareClass>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An ontology entity related to a stock (a person, product, partner and so on), as
/// returned by `stocks().entities()`.
///
/// Address the entity by `urlSlug` (the handle the metric and document endpoints take) and
/// label it with `displayName`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockEntity {
    /// Human-readable name, e.g. `"Tim Cook"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Entity type, e.g. `"PERSON"`, `"COMPANY"`, `"PRODUCT_OR_SERVICE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Ticker of the stock this entity is related to.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_stock: Option<String>,
    /// Handle the metric and document endpoints address this entity by. `null` when it has none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// A person's title, e.g. `"Executive Chairman"`. `null` for non-people.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// A product's category. `null` for non-products.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// App Store id when the product has a tracked companion app. Omitted otherwise.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `stocks().graph()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetStockGraphOptions {
    /// Hops from the stock's own company node: `1` (default) or `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<i64>,
    /// Maximum non-root nodes, 1 to 200 (default 75). The root is always included in addition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap: Option<i64>,
}

impl GetStockGraphOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `depth`.
    pub fn depth(mut self, value: impl Into<i64>) -> Self {
        self.depth = Some(value.into());
        self
    }

    /// Sets `cap`.
    pub fn cap(mut self, value: impl Into<i64>) -> Self {
        self.cap = Some(value.into());
        self
    }
}

/// One node in a `StockGraph`. Every identifier in the graph is a `slug`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GraphNode {
    /// Handle for this entity, the same one the metric and document endpoints take.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub slug: String,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// `"COMPANY"`, `"PERSON"`, `"PRODUCT_OR_SERVICE"`, `"ORGANIZATION"`, `"PUBLISHER"`, `"TOPIC"`, ...
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Product category, present only on PRODUCT_OR_SERVICE nodes when known.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One typed relationship in a `StockGraph`, between two node slugs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GraphEdge {
    /// Slug of the node the relationship starts from.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Slug of the node the relationship points to.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Relationship type, e.g. `"LEADS"`, `"FOUNDED"`, `"PRODUCT_OF"`, `"VARIANT_OF"`, `"PEER"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// `"DIRECTED"` (source to target) or `"BIDIRECTIONAL"` (for example peers).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Extra facts about the relationship, all values as strings. Keys depend on the edge
    /// type, for example `role` and `since` on `LEADS`, `year` on `FOUNDED`. Empty when the
    /// edge carries none.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub properties: std::collections::HashMap<String, String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A product family and the slugs of its member products.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GraphProductFamily {
    /// Parent product's slug, e.g. `"iPhone"`. Join to nodes[].slug for its displayName label.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// Slugs of the products in the family.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub members: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Node slugs in a `StockGraph`, grouped by role relative to the stock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GraphGroups {
    /// The API's `people` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub people: Vec<String>,
    /// The API's `products` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub products: Vec<String>,
    /// The API's `productFamilies` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub product_families: Vec<GraphProductFamily>,
    /// Peer companies.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub peers: Vec<String>,
    /// The API's `organizations` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub organizations: Vec<String>,
    /// The API's `publishers` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub publishers: Vec<String>,
    /// The API's `topics` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub topics: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Size of a `StockGraph`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GraphCounts {
    /// The API's `nodes` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes: Option<i64>,
    /// The API's `edges` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edges: Option<i64>,
    /// Node count per node `type`, e.g. `{ PERSON: 6, PRODUCT_OR_SERVICE: 23 }`.
    #[serde(default, deserialize_with = "crate::de::map_i64")]
    pub by_type: std::collections::HashMap<String, i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The company knowledge graph around one stock, from `GET /api/v1/stocks/{ticker}/graph`:
/// the people, products, peers and other entities linked to the company, and the typed
/// relationships between them. Every identifier is a slug.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockGraph {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Slug of the stock's own company node, the graph's starting point.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    /// Depth the graph was walked to (1 or 2).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<i64>,
    /// Node cap applied to this response.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap: Option<i64>,
    /// True when the cap cut the graph short.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    /// Nodes left out because they carry no slug.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub omitted: Option<i64>,
    /// The API's `counts` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<GraphCounts>,
    /// The API's `groups` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<GraphGroups>,
    /// The API's `nodes` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub nodes: Vec<GraphNode>,
    /// The API's `edges` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub edges: Vec<GraphEdge>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Per-source tone for a stock: where the conversation is, and how it leans.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentSourceTone {
    /// "News", "Reddit", "X", "YouTube", "Substack".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// "Bullish" | "Neutral" | "Bearish".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Whole-number percent of this stock's mentions, not a fraction. Each source's share is
    /// rounded independently, so the array sums to about 100 rather than exactly 100: 101 is
    /// common and is not a data error. Do not use the shares to reconstruct per-source counts.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_share: Option<f64>,
    /// Exact polarity in [-1, 1].
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A news story moving a stock's sentiment, with its own tone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentDriver {
    /// The API's `title` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Tone of this driver in [-1, 1].
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.stocks().sentiment()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockSentiment {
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
    /// ISO date (YYYY-MM-DD) the data is current as of.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Today's SentiSense Score: a 0-centered composite of sentiment and mentions, unbounded.
    ///
    /// `null` until the day's first reading lands (mid-morning US Eastern, later at weekends): a
    /// timing state meaning "no reading yet", never a Score of zero, since a measured 0 is served
    /// as `0`. Do not coerce it to 0. For a figure that is always present, read the 30-day fields
    /// (`sentisenseScoreAvg30d`, `scoreLabel`, `direction`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentisense_score: Option<f64>,
    /// 30-day average Score, the stable regime figure.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentisense_score_avg30d: Option<f64>,
    /// True when today's scored bucket has fewer than 10 directional mentions (bullish plus
    /// bearish), false at 10 or more. The Score is still served. Absent when the reading or its
    /// sample metadata is unavailable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentisense_score_thin_sample: Option<bool>,
    /// True when the rows behind the 30-day average hold fewer than 20 directional mentions,
    /// false at 20 or more. Absent when sample metadata is unavailable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentisense_score_avg30d_thin_sample: Option<bool>,
    /// The API's `sentisenseScoreDelta30d` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentisense_score_delta30d: Option<f64>,
    /// Seven-band label of the 30-day average.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_label: Option<String>,
    /// "Bullish" | "Neutral" | "Bearish", from the 30-day average.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Same three bands, from today's read. `null` whenever `sentisenseScore` is, until the day's
    /// first reading lands; `direction`, from the 30-day average, is the fallback.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_direction: Option<String>,
    /// "UP" | "DOWN" | "FLAT".
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trend: Option<String>,
    /// Daily Score series.
    #[serde(default, deserialize_with = "crate::de::series")]
    pub score_sparkline: Vec<f64>,
    /// Mention volume of the latest New York daily bucket with data: today's once it lands,
    /// otherwise an earlier day, which `narrative` and `faq` name. `null` when there is none.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions: Option<i64>,
    /// 30-day average mentions per day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions_avg30d: Option<f64>,
    /// Latest share of voice, as a fraction (0.021 = 2.1%). Note this is NOT the same unit as `mentionShare`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_dominance: Option<f64>,
    /// Per-source tone, loudest source first.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub by_source: Vec<SentimentSourceTone>,
    /// The API's `relatedTickers` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub related_tickers: Vec<StockSentimentRelatedTicker>,
    /// The API's `drivers` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub drivers: Vec<SentimentDriver>,
    /// Plain-language summary of why the Score sits where it does.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub narrative: Option<String>,
    /// The API's `faq` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub faq: Vec<StockSentimentFaq>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Inline object type of `StockSentimentRelatedTicker`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockSentimentRelatedTicker {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Inline object type of `StockSentimentFaq`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockSentimentFaq {
    /// The API's `question` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// The API's `answer` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`ChartData`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ChartDataPoint {
    /// Unix timestamp in milliseconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// The API's `date` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The API's `open` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<f64>,
    /// The API's `high` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high: Option<f64>,
    /// The API's `low` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<f64>,
    /// The API's `close` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close: Option<f64>,
    /// The API's `volume` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// US-equity market session: "pre" (04:00–09:30 ET), "regular" (09:30–16:00 ET),
    /// or "post" (16:00–20:00 ET). Populated for intraday timeframes (1D / 5D / 1W / 1M);
    /// `null` for daily / weekly bars (3M and longer) that span whole sessions.
    ///
    /// Known values: `"pre"`, `"regular"`, `"post"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// True when the bar is restated to the stock's current share count rather than served as it
    /// printed at the time. Always true on this endpoint.
    ///
    /// A stock that has split since a bar was printed would otherwise show that bar on a different
    /// basis from the current one, so both prices and volume are converted to current shares. The
    /// practical consequence is on `volume`: for a stock with a large cumulative split factor, older
    /// bars can report share counts many times the raw prints of the day, which is the restatement
    /// and not an error. Prices through `5Y` are split-adjusted; `10Y` and `MAX` are split- and
    /// dividend-adjusted.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjusted: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.stocks().chart()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ChartData {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `timeframe` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<String>,
    /// The API's `data` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub data: Vec<ChartDataPoint>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.stocks().market_status()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketStatus {
    /// The API's `status` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// When the status was computed (epoch milliseconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// How one period's EPS was restated to the current share basis, on the rows that carry it.
///
/// Reproduce the original figure by dividing the served value by `multiplier`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EpsBasisRepair {
    /// Which EPS fields on the row were restated, in the order `epsBasic`, `epsDiluted`, `eps`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub fields: Vec<String>,
    /// Restated value divided by the value the provider reported: `0.25` for a 4-for-1 split.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplier: Option<f64>,
    /// Execution dates of the splits the provider had not applied to this row's EPS, newest first,
    /// as `YYYY-MM-DD`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub split_execution_dates: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The SEC filing a pre-IPO quarter was read from, in `Fundamentals`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PreIpoFiling {
    /// SEC form type, for example `"10-Q"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// SEC accession number, `0000000000-00-000000`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accession: Option<String>,
    /// Day it was filed, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filed_date: Option<String>,
    /// Where in the filing the figures appear.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One period of filed financial statement data from `stocks().fundamentals()`.
///
/// Amounts are in `reported_currency`. `None` means unavailable, never zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Fundamentals {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// `"Q1"` to `"Q4"` on a quarterly period, `"FY"` on an annual one, on the company's own
    /// fiscal calendar.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period: Option<String>,
    /// The company's own fiscal-year label, such as `"2026"`: text, as the API sends it. It can
    /// differ from the calendar year of `periodEndDate`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year: Option<String>,
    /// Last day of the period, `"YYYY-MM-DD"`. The field to sort and join on.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<String>,
    /// Months the period covers: 3 for a quarter, 6 for a company that reports half-years, 12
    /// for a year. `null` when the span cannot be established.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_months: Option<i64>,
    /// Day the statement was filed, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filing_date: Option<String>,
    /// The company's current name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The currency the filer reports in ("USD", "KRW", "EUR", ...). Statement figures are as
    /// reported in this currency and are never converted to US dollars: foreign companies listed
    /// as ADRs file in their home currency while their listed share price is in USD. Absent means
    /// the currency is unknown, not implicitly USD. For non-USD filers the API serves `peRatio`,
    /// `psRatio`, and `pbRatio` as `null` on purpose (a USD price over a home-currency per-share
    /// figure is a unit mismatch); do not recompute them client-side.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_currency: Option<String>,
    /// Total revenue, in the reporting currency (see `reportedCurrency`). `null` means no
    /// figure is available, never zero.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue: Option<f64>,
    /// Cost of revenue, in the reporting currency.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_of_revenue: Option<f64>,
    /// Gross profit, in the reporting currency. Many companies report none, and it is then
    /// `null`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_profit: Option<f64>,
    /// Operating income, in the reporting currency. `null` when the company's own filings carry
    /// no such line, which is common for banks and insurers.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operating_income: Option<f64>,
    /// Net income for the period, in the reporting currency. Not necessarily the figure behind
    /// the per-share earnings.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_income: Option<f64>,
    /// Earnings per share on a mixed basis: basic on most rows, diluted on some. Prefer
    /// `epsBasic` or `epsDiluted`, which name their basis.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps: Option<f64>,
    /// Total assets, in the reporting currency.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_assets: Option<f64>,
    /// Total liabilities, in the reporting currency.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_liabilities: Option<f64>,
    /// Total shareholders' equity, in the reporting currency.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_equity: Option<f64>,
    /// Current assets, in the reporting currency. `null` when the balance sheet reports no such
    /// total, as for banks and insurers.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_assets: Option<f64>,
    /// Current liabilities, in the reporting currency. `null` on the same terms as
    /// `currentAssets`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_liabilities: Option<f64>,
    /// Cash and cash equivalents, in the reporting currency, without short-term investments.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash: Option<f64>,
    /// Total debt, in the reporting currency.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debt: Option<f64>,
    /// Long-term debt, in the reporting currency.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_term_debt: Option<f64>,
    /// Net cash from operating activities, in the reporting currency (see `reportedCurrency`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operating_cash_flow: Option<f64>,
    /// Net cash from investing activities, in the reporting currency.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub investing_cash_flow: Option<f64>,
    /// Net cash from financing activities, in the reporting currency.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub financing_cash_flow: Option<f64>,
    /// Capital expenditure, in the reporting currency, signed as filed: normally NEGATIVE,
    /// because it is an outflow. Take the absolute value before treating it as a magnitude.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capital_expenditure: Option<f64>,
    /// Free cash flow, in the reporting currency: `operatingCashFlow - Math.abs(capitalExpenditure)`.
    ///
    /// `null` rather than a guess when the period's capital expenditure is not available, so a
    /// screen for positive free cash flow can never match on a fabricated number. Do not
    /// substitute `operatingCashFlow + investingCashFlow`: investing cash flow also carries
    /// marketable-securities and acquisition activity, which for a company holding a large
    /// securities portfolio is wrong by billions and can flip the sign.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_cash_flow: Option<f64>,
    /// Basic earnings per share. Always the basic figure, on every data source, unlike `eps`,
    /// whose basis depends on which source served the row.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_basic: Option<f64>,
    /// Diluted earnings per share. `null` when the provider reports no diluted figure.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_diluted: Option<f64>,
    /// Present when this row's EPS was restated, and `null` on almost every row.
    ///
    /// Per-period EPS is served as the provider reports it, and is restated for a small list of
    /// named issuers and nowhere else. A provider that restates a company's share counts for a
    /// split but leaves some older rows' EPS on the pre-split basis produces rows that contradict
    /// themselves; where that has been checked against the company's own filing, the EPS on the
    /// affected rows is divided by the split ratio so it agrees with the share count beside it.
    /// Share counts and net income are never changed.
    ///
    /// `null` means no EPS repair was applied to this row. It does NOT mean the row's EPS and share
    /// count are known to be on the same basis: an unlisted issuer, a row whose figures did not
    /// qualify, and a row whose split history could not be read all carry `null`.
    ///
    /// This marker describes per-period EPS only. The repair never changes `epsTTM` or the other
    /// trailing-twelve-month figures, and the marker never describes a trailing adjustment: those are
    /// assembled separately, and whether they carry a split adjustment of their own depends on which
    /// source served them.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_basis_repair: Option<EpsBasisRepair>,
    /// The provider's bottom-line income line, which can differ from `netIncome` in size and in
    /// sign. Published as the provider states it; it is not promised to reconcile with either EPS
    /// field, and neither is `netIncome`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom_line_net_income: Option<f64>,
    /// Basic weighted-average shares for the period. An average ACROSS the period, not a count at
    /// period end, so it is not a correct input to a market capitalisation or a book value per
    /// share. `null` when the provider reports none.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_average_shares_basic: Option<i64>,
    /// Diluted weighted-average shares for the period. Same caveat as the basic count: it is an
    /// average across the period, not a period-end count. `null` when the provider reports none.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_average_shares_diluted: Option<i64>,
    /// `grossProfit / revenue`, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_margin: Option<f64>,
    /// `operatingIncome / revenue`, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operating_margin: Option<f64>,
    /// `netIncome / revenue`, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_margin: Option<f64>,
    /// `currentAssets / currentLiabilities`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_ratio: Option<f64>,
    /// `debt / totalEquity`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debt_to_equity: Option<f64>,
    /// Return on equity, in percent, over twelve months. `null` on a quarterly history row.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roe: Option<f64>,
    /// Return on assets, in percent, over twelve months. `null` on a quarterly history row.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roa: Option<f64>,
    /// Revenue over the trailing twelve months, in the reporting currency. This and the fields
    /// below it, down to `currentPrice`, are filled only on a single period and are `null` on
    /// every history row.
    #[serde(rename = "revenueTTM")]
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_ttm: Option<f64>,
    /// Net income over the trailing twelve months, in the reporting currency.
    #[serde(rename = "netIncomeTTM")]
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_income_ttm: Option<f64>,
    /// Earnings per share over the trailing twelve months, diluted where a diluted figure
    /// exists.
    #[serde(rename = "epsTTM")]
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_ttm: Option<f64>,
    /// Filed periods in the trailing-twelve-month window: 4 for a quarterly filer, 2 for a
    /// half-year filer.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarters_included: Option<i64>,
    /// Price to earnings. `null` for a company that does not report in US dollars, and when the
    /// earnings are zero or negative.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pe_ratio: Option<f64>,
    /// Price to book value. `null` for a company that does not report in US dollars.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pb_ratio: Option<f64>,
    /// Price to sales. `null` for a company that does not report in US dollars.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ps_ratio: Option<f64>,
    /// Market capitalization in US dollars. Latest period only.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<f64>,
    /// A delayed price in US dollars. Latest period only, and `null` on an account without
    /// market prices.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The SEC filing a pre-IPO quarter was read from. `null` on every other row.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_ipo_filing: Option<PreIpoFiling>,
    /// When the row was last fetched (epoch seconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched_at: Option<i64>,
    /// SEC accession number (`0000000000-00-000000`) of the newest filing behind the period's
    /// SEC-sourced lines. Present only when `lineSources` is.
    ///
    /// This and the two fields below are present only on a period served from an SEC-backed
    /// record, and absent (not null) on every other period. A period that carries them today may
    /// not tomorrow. When they are absent the row does not say which source served it.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    /// ISO date `"YYYY-MM-DD"` the `sourceRef` filing was filed. Present only when `lineSources` is.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_filed: Option<String>,
    /// The statement lines read from the company's SEC filing, keyed by field name, for example
    /// `lineSources.revenue`. A line not listed came from the data provider. Absent when no line
    /// on the period is SEC-sourced. Where two sources disagree on a line, prefer the SEC-sourced
    /// one. Lines read from the filing are served as filed, in whole units.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub line_sources: std::collections::HashMap<String, FundamentalsLineSource>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One statement line read from the company's SEC filing, as listed in `Fundamentals.lineSources`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsLineSource {
    /// Always `"SEC"`: only SEC-sourced lines are listed.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// SEC accession number of the filing, `0000000000-00-000000`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accession: Option<String>,
    /// ISO date `"YYYY-MM-DD"` the filing was filed.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filed: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// What `stocks().fundamentals_history()` returns: up to 40 quarters or 20 years of periods,
/// newest first by `periodEndDate`.
///
/// Each period is the object `Fundamentals` describes, with the trailing-twelve-month,
/// price-ratio and market fields (`revenueTTM`, `netIncomeTTM`, `epsTTM`, `quartersIncluded`,
/// `peRatio`, `pbRatio`, `psRatio`, `marketCap`, `currentPrice`) null on every row; those are
/// filled only by `fundamentals()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsHistory {
    /// The canonical spelling of the security answered for: `BRK-A` and `BRKA` both return
    /// `"BRK.A"`, and a recognised former ticker returns the current one.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// `"quarterly"` or `"annual"`, as requested.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<String>,
    /// Number of periods returned, below `limit` when fewer exist.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// A fixed explanation when `periods` is empty: a ticker with no statements (an unknown
    /// symbol, an ETF, a very recent listing) resolves with `count: 0`, an empty `periods` and this
    /// reason, not a `NotFoundError`. Read it only when `periods` is empty.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Newest first. Two rows can share a `periodEndDate` when the provider republished a period.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub periods: Vec<Fundamentals>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Trailing-twelve-month snapshot from `stocks().current_fundamentals()`: TTM ratios,
/// a different shape from the per-period statement data in `Fundamentals`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TtmFundamentals {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `currentPrice` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `peTTM` value.
    #[serde(rename = "peTTM", default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pe_ttm: Option<f64>,
    /// The API's `psTTM` value.
    #[serde(rename = "psTTM", default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ps_ttm: Option<f64>,
    /// The API's `epsTTM` value.
    #[serde(rename = "epsTTM", default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_ttm: Option<f64>,
    /// The API's `revenueTTM` value.
    #[serde(rename = "revenueTTM", default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_ttm: Option<f64>,
    /// The API's `quartersIncluded` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarters_included: Option<i64>,
    /// Currency of `epsTTM` and `revenueTTM`; `currentPrice` stays in US dollars. Absent when
    /// unknown.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_currency: Option<String>,
    /// When the figures were last fetched (epoch seconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched_at: Option<i64>,
    /// False when there is not enough filed history to compute the TTM figures.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// Populated when `available` is false, explaining why.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`FundamentalsPeriodsResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsPeriod {
    /// The API's `fiscalPeriod` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period: Option<String>,
    /// The company's own fiscal-year label, such as `"2026"`: text, as the API sends it.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year: Option<String>,
    /// Last day of the period, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<String>,
    /// Day the report was filed, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filing_date: Option<String>,
    /// `"quarterly"` or `"annual"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// What `stocks().fundamentals_periods()` returns: the periods are in `periods`, not at
/// the top level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsPeriodsResponse {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `periods` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub periods: Vec<FundamentalsPeriod>,
    /// Populated when no periods are available, explaining why.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One settlement-date reading in `ShortInterest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ShortInterestDataPoint {
    /// Shares sold short and not yet covered as of `settlementDate`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_interest: Option<i64>,
    /// `shortInterest` divided by `avgDailyVolume`: trading days to cover at average volume.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days_to_cover: Option<f64>,
    /// Average daily trading volume, in shares.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_daily_volume: Option<i64>,
    /// ISO date `"YYYY-MM-DD"` of the settlement this reading is for.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement_date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Short interest history from `stocks().short_interest()`, newest first. An unknown
/// ticker returns an empty `dataPoints` array and `count: 0`, not an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ShortInterest {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `dataPoints` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub data_points: Vec<ShortInterestDataPoint>,
    /// Number of entries in `dataPoints`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Free float from `stocks().float()`. An unknown ticker returns every field other than
/// `ticker` as `null`, not an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FloatInfo {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Shares available to trade publicly. `0` means the symbol has no free float, as with
    /// funds such as SPY or QQQ. Shares outstanding is not on this response; read it from
    /// the fundamentals endpoints.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_float: Option<i64>,
    /// Free float as percentage points of shares outstanding: `92.1` means 92.1%.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_float_percent: Option<f64>,
    /// Date the float figure is effective: `"YYYY-MM-DD"` or `"YYYY-MM-DD HH:mm:ss"`
    /// depending on the data source, so parse it leniently.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One trading day in `ShortVolume`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ShortVolumeDataPoint {
    /// Shares sold short that day on the reporting venues.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_volume: Option<i64>,
    /// Total shares traded that day on the same reporting venues, not consolidated volume.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_volume: Option<i64>,
    /// `shortVolume` as percentage points of `totalVolume`: `41.04` means 41.04%.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_volume_ratio: Option<f64>,
    /// ISO date `"YYYY-MM-DD"` of the trading day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Daily short volume from `stocks().short_volume()`, newest first. An unknown ticker
/// returns an empty `dataPoints` array and `count: 0`, not an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ShortVolume {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `dataPoints` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub data_points: Vec<ShortVolumeDataPoint>,
    /// Number of entries in `dataPoints`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `stocks().short_interest()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetShortInterestOptions {
    /// Settlement dates to return. Omitted, the API returns 24.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetShortInterestOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `stocks().short_volume()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetShortVolumeOptions {
    /// Trading days to return. Omitted, the API returns 90.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetShortVolumeOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Returned by `client.stocks().ai_summary()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AISummary {
    /// The ticker answered for.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Company name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// `"READY"`, `"DRAFT"`, `"NOT_AVAILABLE"` or `"ERROR"`. Only `"READY"` carries a report.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Why there is no report. Present on every status other than `"READY"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_reason: Option<String>,
    /// `"SUMMARY"` for the basic depth, `"FULL"` for the deep one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_type: Option<String>,
    /// Report date encoded as yymmdd, such as `260520`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// When the report was last updated (epoch milliseconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<i64>,
    /// The report's sections by name. Read them in the order of `sectionOrder`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub sections: std::collections::HashMap<String, AISummarySection>,
    /// Section names in reading order.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub section_order: Vec<String>,
    /// Moat quality from 0 to 10. Deep report only; `null` when not assessed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moat_rating: Option<i64>,
    /// Exposure to AI disruption: `"Low"`, `"Medium"`, `"High"` or `"Critical"`. Deep report
    /// only; `null` when not assessed.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_disruption_risk: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One section of an AI research report, in `AISummary`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AISummarySection {
    /// The section's text, in Markdown.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Instructions for placing charts and widgets in the text, as plain JSON.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub directives: Vec<serde_json::Map<String, serde_json::Value>>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.stocks().chart()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetChartOptions {
    /// Chart range. "MAX" returns the full available history (up to ~26 years) as monthly bars;
    /// "10Y" and "5Y" return weekly bars.
    ///
    /// Price basis differs by range, so do not compare closes across two ranges without
    /// checking this: "10Y" and "MAX" are split- and dividend-adjusted, while "5Y" and every
    /// shorter range are split-adjusted only. A "5Y" weekly close equals the "1Y" daily close of
    /// that week's last trading day; the "10Y" bar for the same week is lower by the dividends
    /// paid since, and the gap widens the further back you read.
    ///
    /// "ALL" is a legacy alias of "5Y" that the API still accepts.
    ///
    /// Known values: `"1D"`, `"5D"`, `"1W"`, `"1M"`, `"3M"`, `"6M"`, `"1Y"`, `"5Y"`, `"10Y"`, `"MAX"`, `"ALL"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<String>,
}

impl GetChartOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `timeframe`.
    pub fn timeframe(mut self, value: impl Into<String>) -> Self {
        self.timeframe = Some(value.into());
        self
    }
}

/// Options for `client.stocks().images()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetImagesOptions {
    /// The API's `forced` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forced: Option<bool>,
}

impl GetImagesOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `forced`.
    pub fn forced(mut self, value: impl Into<bool>) -> Self {
        self.forced = Some(value.into());
        self
    }
}

/// Options for `client.stocks().descriptions()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetDescriptionsOptions {
    /// The API's `forced` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forced: Option<bool>,
}

impl GetDescriptionsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `forced`.
    pub fn forced(mut self, value: impl Into<bool>) -> Self {
        self.forced = Some(value.into());
        self
    }
}

/// Options for `client.stocks().similar()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetSimilarOptions {
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetSimilarOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.stocks().etfs()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetStockEtfsOptions {
    /// Return at most this many rows. Omitted, 0 or negative returns every row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetStockEtfsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.stocks().ai_summary()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetAISummaryOptions {
    /// `"basic"` (the default) for the one-paragraph summary, or `"deep"` for the full report.
    ///
    /// Known values: `"basic"`, `"deep"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<String>,
}

impl GetAISummaryOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `depth`.
    pub fn depth(mut self, value: impl Into<String>) -> Self {
        self.depth = Some(value.into());
        self
    }
}

/// The window for `client.stocks().metrics_breakdown()`. The API requires both ends.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetMetricsBreakdownOptions {
    /// Start of the window, in epoch milliseconds.
    pub start_time: i64,
    /// End of the window, in epoch milliseconds.
    pub end_time: i64,
}

impl GetMetricsBreakdownOptions {
    /// The window between two instants, in epoch milliseconds.
    pub fn new(start_time: i64, end_time: i64) -> Self {
        Self {
            start_time,
            end_time,
        }
    }
}

/// Options for `client.stocks().fundamentals()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetFundamentalsOptions {
    ///
    /// Known values: `"quarterly"`, `"annual"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<String>,
    /// The API's `fiscalPeriod` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period: Option<String>,
    /// The API's `fiscalYear` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year: Option<i64>,
}

impl GetFundamentalsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `timeframe`.
    pub fn timeframe(mut self, value: impl Into<String>) -> Self {
        self.timeframe = Some(value.into());
        self
    }

    /// Sets `fiscalPeriod`.
    pub fn fiscal_period(mut self, value: impl Into<String>) -> Self {
        self.fiscal_period = Some(value.into());
        self
    }

    /// Sets `fiscalYear`.
    pub fn fiscal_year(mut self, value: impl Into<i64>) -> Self {
        self.fiscal_year = Some(value.into());
        self
    }
}

/// Options for `stocks().fundamentals_history()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetFundamentalsHistoryOptions {
    /// `"quarterly"` (the API's default) or `"annual"`.
    ///
    /// Known values: `"quarterly"`, `"annual"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<String>,
    /// Periods to return. The API defaults to 12 quarters or 10 years and clamps anything above
    /// 40 quarters or 20 years to that cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetFundamentalsHistoryOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `timeframe`.
    pub fn timeframe(mut self, value: impl Into<String>) -> Self {
        self.timeframe = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `stocks().fundamentals_pe()`: `interval`, and either `range` or a `from`/`to`
/// window, never both. Left empty, the API serves quarterly points over 5 years.
///
/// Setting `range` together with `from` or `to` is refused with
/// [`Error::InvalidRequest`](crate::Error::InvalidRequest) before any request is made.
///
/// ```
/// use sentisense::types::GetFundamentalsPeOptions;
///
/// let weekly = GetFundamentalsPeOptions::new().interval("weekly").range("1Y");
/// let window = GetFundamentalsPeOptions::new().from("2024-01-01").to("2025-12-31");
/// ```
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetFundamentalsPeOptions {
    /// Spacing of the history points. `"quarterly"` (the API's default) puts one point on the
    /// first session after each filing.
    ///
    /// Known values: `"daily"`, `"weekly"`, `"quarterly"`, `"annual"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    /// How far back the history reaches, counted from the newest session. `"5Y"` when omitted.
    /// Not combined with `from` or `to`.
    ///
    /// Known values: `"1Y"`, `"3Y"`, `"5Y"`, `"10Y"`, `"MAX"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    /// First history date, `"YYYY-MM-DD"`, inclusive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Last history date, `"YYYY-MM-DD"`, inclusive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl GetFundamentalsPeOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `interval`.
    pub fn interval(mut self, value: impl Into<String>) -> Self {
        self.interval = Some(value.into());
        self
    }

    /// Sets `range`.
    pub fn range(mut self, value: impl Into<String>) -> Self {
        self.range = Some(value.into());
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
}

/// The trailing P/E at the latest price, in [`FundamentalsPe::trailing`]: the price over
/// diluted GAAP EPS for the last twelve months.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsPeTrailing {
    /// `"GAAP_DILUTED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    /// `"TTM_QUARTERS_Q4_FROM_10K"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// When the price is from, Unix milliseconds; `None` when the price is undated, as outside
    /// regular hours.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_as_of: Option<i64>,
    /// Trailing twelve-month diluted EPS on today's share basis; `None` without a twelve-month
    /// window.
    #[serde(rename = "epsTTM", default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_ttm: Option<f64>,
    /// `None` when `not_meaningful` is true or `unavailable_reason` is set.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pe_ratio: Option<f64>,
    /// True when `eps_ttm` is at or below zero, or the ratio would be above 1,000.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_meaningful: Option<bool>,
    /// Last day of the newest period in the window, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<String>,
    /// True when the window's fourth quarter is the annual report's EPS minus the first three
    /// quarters.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q4_derived: Option<bool>,
    /// True when the company's next report after `period_end_date` is past its filing deadline.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statements_overdue: Option<bool>,
    /// Why there is no figure, e.g. `"NO_STATEMENTS"` or `"NON_USD_STATEMENTS"`; `None` when
    /// there is one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One fiscal year's consensus, in [`FundamentalsPeForward::fy1`] and `fy2`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsPeFiscalYear {
    /// Last day of the fiscal year, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period_end: Option<String>,
    /// The analysts' mean EPS estimate for the year.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_mean: Option<f64>,
    /// The year's weight in `eps_ntm`; `None` when there is no `eps_ntm`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f64>,
    /// The price over `estimate_mean`; `None` when `not_meaningful` is true.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pe_ratio: Option<f64>,
    /// True when the ratio is not meaningful.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_meaningful: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The forward P/E at the latest price, in [`FundamentalsPe::forward`]: the price over the
/// analysts' mean EPS estimate for the next twelve months (adjusted consensus, a different
/// basis from trailing). Its price is the one behind `trailing.price_as_of`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsPeForward {
    /// `"ADJUSTED_CONSENSUS"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    /// `"NTM_FY1_FY2_TIME_WEIGHTED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// `"MEAN"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statistic: Option<String>,
    /// Mean EPS estimate for the next twelve months.
    #[serde(rename = "epsNTM", default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_ntm: Option<f64>,
    /// `None` when `not_meaningful` is true or `unavailable_reason` is set.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pe_ratio: Option<f64>,
    /// True when the ratio is not meaningful.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_meaningful: Option<bool>,
    /// The day the estimates were last refreshed, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimates_refreshed_on: Option<String>,
    /// Why there is no figure, e.g. `"NO_ESTIMATES"` or `"STALE_ESTIMATES"`; `None` when there
    /// is one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<String>,
    /// The current fiscal year, PRO. A free key gets it for the sample companies and no `fy1`
    /// key for any other ticker. `None` when absent, or when the year has no usable estimate.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fy1: Option<FundamentalsPeFiscalYear>,
    /// The next fiscal year, PRO, served like `fy1`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fy2: Option<FundamentalsPeFiscalYear>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One point of a trailing P/E history, oldest first. The period fields are on quarterly and
/// annual points only, and `filing_date` is absent when the filing date is unknown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsPePoint {
    /// The session, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Trailing EPS from the filings public before that session.
    #[serde(rename = "epsTTM", default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps_ttm: Option<f64>,
    /// That session's split-adjusted close over `eps_ttm`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pe_ratio: Option<f64>,
    /// True when the ratio is not meaningful.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_meaningful: Option<bool>,
    /// The fiscal year of the period whose filing the point marks, in the labels of
    /// `fundamentals_history()`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year: Option<String>,
    /// The fiscal period of that filing.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period: Option<String>,
    /// That period's last day; joins `period_end_date` in `fundamentals_history()`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<String>,
    /// The day that period was filed, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filing_date: Option<String>,
    /// True when the period's fourth quarter is derived from the annual report.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q4_derived: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The trailing P/E over time, in [`FundamentalsPe::history`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsPeHistory {
    /// The `range` used; `None` when `from` or `to` was sent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    /// The spacing of the points.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    /// `"CLOSE_SPLIT_ADJUSTED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_basis: Option<String>,
    /// Date of the first point; `None` when there are none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_date: Option<String>,
    /// Date of the last point; `None` when there are none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_date: Option<String>,
    /// Oldest first.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub points: Vec<FundamentalsPePoint>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Price-to-earnings for one stock, from `stocks().fundamentals_pe()`: the trailing and
/// forward P/E at the latest price and the trailing P/E over time. The response carries no
/// prices. A ticker with no statements (an ETF, a very recent listing) resolves with an
/// `unavailable_reason` on each block and no points, not an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FundamentalsPe {
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// The ticker answered for.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The currency of the company's statements; P/E is computed for US-dollar statements
    /// only.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_currency: Option<String>,
    /// The trailing P/E at the latest price.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trailing: Option<FundamentalsPeTrailing>,
    /// The forward P/E at the latest price.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forward: Option<FundamentalsPeForward>,
    /// The trailing P/E over time.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<FundamentalsPeHistory>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One fiscal period in [`HistoricalRevenue::data_points`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HistoricalRevenuePoint {
    /// The fiscal period label, such as `"Q4"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_period: Option<String>,
    /// The fiscal year label, such as `"2026"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year: Option<String>,
    /// Last day of the period, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// The day the period was filed, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filing_date: Option<String>,
    /// Revenue.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue: Option<f64>,
    /// `None` for a period whose cost of revenue fails the consistency check.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_profit: Option<f64>,
    /// Operating income.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operating_income: Option<f64>,
    /// Net income.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_income: Option<f64>,
    /// Earnings per share.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eps: Option<f64>,
    /// The filer's reporting currency for the amounts. Absent when unknown, not implicitly
    /// USD.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_currency: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The income-statement series from `stocks().historical_revenue()`: revenue, gross profit,
/// operating income, net income and EPS per fiscal period, recent periods only (roughly the
/// last three to four years). For longer history use `stocks().fundamentals_history()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HistoricalRevenue {
    /// The ticker answered for.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// `"quarterly"` or `"annual"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<String>,
    /// Number of entries in `data_points`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Set when there is no data: `data_points` is then empty.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// One entry per fiscal period.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub data_points: Vec<HistoricalRevenuePoint>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An added, removed or modified region of the risk factors section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WhatChangedBlock {
    /// Change type, one of `added`, `removed` or `modified`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op: Option<String>,
    /// Similarity.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub similarity: Option<f64>,
    /// Old excerpt.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_excerpt: Option<String>,
    /// New excerpt.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_excerpt: Option<String>,
    /// Old paragraphs.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_paragraphs: Option<i64>,
    /// New paragraphs.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_paragraphs: Option<i64>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Detailed comparison of risk factors with the previous filing of the same form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WhatChangedDiff {
    /// Blocks.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub blocks: Vec<WhatChangedBlock>,
    /// Paragraphs added.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paragraphs_added: Option<i64>,
    /// Paragraphs removed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paragraphs_removed: Option<i64>,
    /// Paragraphs modified.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paragraphs_modified: Option<i64>,
    /// Chars added.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chars_added: Option<i64>,
    /// Chars removed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chars_removed: Option<i64>,
    /// Changed ratio.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_ratio: Option<f64>,
    /// Novelty ratio.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub novelty_ratio: Option<f64>,
    /// Top new terms.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub top_new_terms: Vec<String>,
    /// Identical.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identical: Option<bool>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One filing comparison. A preview can omit the detailed diff.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WhatChangedFiling {
    /// Ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// SEC filing form, 10-K or 10-Q.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form_type: Option<String>,
    /// Accession number of the newer filing.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accession_no: Option<String>,
    /// Filing date in YYYY-MM-DD format.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filed_at: Option<String>,
    /// Fiscal period end date in YYYY-MM-DD format.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Section.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// Extent of changes to the risk factors section, from 0 to 1.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub materiality_score: Option<f64>,
    /// Materiality label.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub materiality_label: Option<String>,
    /// Whether the filing reports no material changes or omits this section.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_material_changes: Option<bool>,
    /// Link to the SEC filing.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edgar_url: Option<String>,
    /// Diff.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<WhatChangedDiff>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Filing comparisons with preview metadata.
pub type WhatChanged = PreviewResponse<Vec<WhatChangedFiling>>;

/// Options for `client.stocks().what_changed()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WhatChangedOptions {
    /// Restrict comparisons to `10-K` or `10-Q`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// Filings to request, 1 to 12 (default 4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl WhatChangedOptions {
    /// Leave every parameter unset to use the API defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Restrict comparisons to `10-K` or `10-Q`.
    pub fn form(mut self, value: impl Into<String>) -> Self {
        self.form = Some(value.into());
        self
    }

    /// Filings to request, 1 to 12 (default 4).
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// One metric of a stock split by the entities it comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricsBreakdown {
    /// The ticker answered for.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The company's entity id, such as `"kb-company-1"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_entity_id: Option<String>,
    /// The metric asked for.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_type: Option<String>,
    /// Start of the window (epoch milliseconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<i64>,
    /// End of the window (epoch milliseconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    /// One row per entity.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub entities: Vec<MetricsBreakdownEntity>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One entity's share of a metric, in `MetricsBreakdown`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MetricsBreakdownEntity {
    /// Entity id, such as `"kb-person-65"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<String>,
    /// Display name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_name: Option<String>,
    /// Entity type, such as `"STOCK"`, `"PERSON"` or `"PRODUCT"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<String>,
    /// Mean of the readings over the window.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_value: Option<f64>,
    /// Readings behind the average.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_count: Option<i64>,
    /// Lowest reading.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_value: Option<f64>,
    /// Highest reading.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_value: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
