//! Response models and request options.
//!
//! Every model is a plain struct that mirrors the JSON the API sends. Field names are the
//! snake_case form of the API's camelCase wire names (`changePercent` is `change_percent`), and
//! the docs quote the wire names. A few conventions hold everywhere:
//!
//! - Require only an identity needed to use a record or a discriminator needed to decode it.
//!   Other fields use `Option` except ordinary collections and the preview flag. Hidden KPI
//!   series stay optional. An absent or null preview flag is false. Missing, null or mistyped
//!   values yield `None` or an empty collection. A reported zero stays `Some(0)`.
//!   A malformed row can be skipped without discarding the rest of a collection.
//! - Fields the API sends that this version does not declare are kept in each model's `extra`
//!   map, so a new field is readable the day it ships.
//! - Counts and epoch timestamps are `i64`; every other number is `f64`. Timestamps are not
//!   all in one unit: each field's doc says whether it is epoch seconds or milliseconds.
//! - Calendar dates are `"YYYY-MM-DD"` strings. Enumerated values (a status, a session) are
//!   strings too, with the known values listed in the field's doc, so a value added later
//!   decodes instead of failing.
//! - Models are `#[non_exhaustive]`: read them freely, and build request options with their
//!   `new()` constructor and setters.
//!
//! # Required response fields
//!
//! These are the only required fields, grouped by Rust field name. Other occurrences of
//! the same name can be optional, including the headline count called `rated`.
//!
//! - `base_ticker` links the bonds to their underlying security. Used by
//!   [`InstitutionalBondFlow`].
//! - `entity_id` links the entry to the entity it describes. Used by [`SentimentEntry`],
//!   [`StoryRelatedEntity`].
//! - `etf_ticker` identifies the fund holding the stock. Used by [`EtfMembership`].
//! - `id` identifies the document, story, series, KPI type, screen or event. Used by [`Document`],
//!   [`StoryCluster`], [`StoryDetail`], [`KpiSeries`], [`KpiTypeEntry`], [`FeaturedScreen`],
//!   [`TrackerEvent`].
//! - `index_id` selects the index the reading belongs to. Used by [`IndexListing`],
//!   [`IndexSnapshot`], [`IndexHistoryResponse`].
//! - `rated` chooses the rated or unrated variant. Used by [`StockRating`], [`StockNotRated`].
//! - `row_id` identifies a row within its tracker table. Used by [`TrackerTableRow`].
//! - `slug` identifies the analyst or graph node. Used by [`AnalystProfile`], [`GraphNode`].
//! - `symbol` identifies the peer stock. Used by [`SimilarStock`].
//! - `ticker` identifies the security the record describes. Used by [`AnalystConsensus`],
//!   [`AnalystConsensusHistory`], [`AnalystAction`], [`AnalystCoverage`],
//!   [`AnalystCoverageBookEntry`], [`AnalystCall`], [`EarningsEvent`], [`RecentEarningsEntry`],
//!   [`EarningsReactionsResponse`], [`RankedReportedEarnings`], [`RankedUpcomingEarnings`],
//!   [`EtfInfo`], [`EtfQuote`], [`EtfHolding`], [`EtfHoldings`], [`EtfAnalystContributor`],
//!   [`EtfAnalystAggregate`], [`EtfInsiderContributor`], [`EtfInsiderAggregate`],
//!   [`EtfSentimentAggregate`], [`InsiderActivitySummary`], [`InsiderTrade`], [`ClusterBuy`],
//!   [`InstitutionalFlow`], [`TickerHolders`], [`InstitutionalOptionFlow`], [`HoldersHistory`],
//!   [`CompanyKpisData`], [`KpiCoverageEntry`], [`AnalystCalledIt`], [`OptionsIntradayHistory`],
//!   [`CongressTrade`], [`RatingBase`], [`StockRating`], [`StockNotRated`], [`ScreenerRow`],
//!   [`EtfScreenerRow`], [`StockPrice`], [`StockQuote`], [`ShareClass`], [`StockDetail`],
//!   [`StockProfile`], [`StockGraph`], [`StockSentiment`], [`StockSentimentRelatedTicker`],
//!   [`ChartData`], [`Fundamentals`], [`FundamentalsHistory`], [`TtmFundamentals`],
//!   [`FundamentalsPeriodsResponse`], [`ShortInterest`], [`FloatInfo`], [`ShortVolume`],
//!   [`AISummary`], [`FundamentalsPe`], [`HistoricalRevenue`].
//! - `tracker_id` identifies the tracker that produced the snapshot. Used by [`TrackerListing`],
//!   [`TrackerSnapshot`].
//! - `url_slug` identifies the institution or member whose record this is. Used by
//!   [`InstitutionHistory`], [`InstitutionSummary`], [`CongressTrade`], [`PoliticianSummary`],
//!   [`PoliticianDirectoryEntry`].

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub use crate::preview::PreviewResponse;

mod analyst;
mod calendar;
mod documents;
mod earnings;
mod entity_metrics;
mod etfs;
mod indexes;
mod insider;
mod insights;
mod institutional;
mod kpis;
mod market_mood;
mod news_signals;
mod ontology;
mod options;
mod politicians;
mod pulse;
mod rating;
mod screener;
mod stocks;
mod trackers;

pub use analyst::*;
pub use calendar::*;
pub use documents::*;
pub use earnings::*;
pub use entity_metrics::*;
pub use etfs::*;
pub use indexes::*;
pub use insider::*;
pub use insights::*;
pub use institutional::*;
pub use kpis::*;
pub use market_mood::*;
pub use news_signals::*;
pub use ontology::*;
pub use options::*;
pub use politicians::*;
pub use pulse::*;
pub use rating::*;
pub use screener::*;
pub use stocks::*;
pub use trackers::*;

/// The flows payload of `client.institutional().flows()`. The same model as
/// [`InstitutionalFlows`]; the call returns `PreviewResponse<Option<InstitutionalFlows>>`, so read the
/// flows with `result.data.map(|flows| flows.inflows)`.
pub type InstitutionalFlowsResponse = InstitutionalFlows;

/// Returned by `client.institutional().holders()`: the usual preview envelope over a
/// [`TickerHolders`] payload, plus envelope fields saying how the ticker you passed was
/// resolved. Read the security answered for, for display and joins, with `data.as_ref().map(|d| &d.ticker)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HoldersResponse {
    /// `true` when the payload was shortened for your plan.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub is_preview: bool,
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// `"PRO_REQUIRED"` on a preview, `None` on a full response.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub preview_reason: Option<String>,
    /// How to lift the gate. Present only on a preview.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// `true` only when a free caller received real, full data because the ticker is one of
    /// the sample companies.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_company: Option<bool>,
    /// Size of the full result set, before any truncation. `None` means "count `data`", never
    /// "zero results".
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// The ticker as you passed it, trimmed and upper-cased.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_ticker: Option<String>,
    /// How the ticker you passed resolved: `"exact"`; `"spelling"`, a separator variant
    /// (`BRKB` for `BRK.B`); `"share_class"`, a separately listed class answered with its own
    /// roster (`GOOG`, `BRK.A`); or `"rename"`, a former ticker answered as the company's
    /// current one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    /// The raw 13F key: the symbol the quarter's filings are recorded under, such as `BRKB`,
    /// or a renamed company's old ticker. It is a lookup key, not for display or joins.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stored_ticker: Option<String>,
    /// The holders payload.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<TickerHolders>,
    /// Envelope fields this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.earnings().summaries()`: the usual preview envelope over a quarter
/// list, plus the envelope `ticker`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarningsSummariesResponse {
    /// `true` when the payload was shortened for your plan.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub is_preview: bool,
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    /// `"PRO_REQUIRED"` on a preview, `None` on a full response.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub preview_reason: Option<String>,
    /// How to lift the gate. Present only on a preview.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// `true` only when a free caller received real, full data because the ticker is one of
    /// the sample companies.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_company: Option<bool>,
    /// Indexed quarters on both tiers. Older responses may omit it.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// The listing the quarters' per-share figures (such as EPS highlights) are quoted for.
    /// Summaries are stored under a company's primary share class, so `BRK-A` answers
    /// `"BRK.B"` and `GOOG` answers `"GOOGL"`. Absent on older responses.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The quarters, newest first.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub data: Vec<EarningsQuarter>,
    /// Envelope fields this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The payload of `client.analyst().called_it()`: the moves of 20% or more over five
/// sessions, newest first, with the calls recorded around each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnalystCalledIt {
    /// The ticker answered for.
    pub ticker: String,
    /// Moves returned.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// The moves, newest first by `moveEndDate`. Empty for a known stock with no qualifying
    /// move.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub moves: Vec<AnalystCalledItMove>,
    /// Fields this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The SentiSense Rating for one stock: where it ranks against the day's rated set.
///
/// The API sends one object with a `rated` flag; this enum splits it on that flag, so match
/// on the variant rather than testing a field for `None`. Having no grade is a normal response,
/// not an error: ETFs and tickers outside the swept universe answer [`NotRated`], and the
/// composition still arrives so a card can render.
///
/// The rating is a *relative* research signal, informational and educational only. It ranks a
/// stock against the others rated that day; it is not financial, investment or trading advice
/// and it is not a recommendation about any security. Carry `disclaimer` wherever you display
/// a grade. Methodology: <https://sentisense.ai/methodology/#sentisense-rating>
///
/// [`NotRated`]: StockRatingResponse::NotRated
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum StockRatingResponse {
    /// The stock has a grade (`rated: true`).
    Rated(StockRating),
    /// The stock has no grade (`rated: false`); `reason` says why.
    NotRated(StockNotRated),
}

impl StockRatingResponse {
    /// `true` for [`StockRatingResponse::Rated`].
    pub fn is_rated(&self) -> bool {
        matches!(self, StockRatingResponse::Rated(_))
    }

    /// The ticker, on either variant.
    pub fn ticker(&self) -> &str {
        match self {
            StockRatingResponse::Rated(r) => &r.ticker,
            StockRatingResponse::NotRated(r) => &r.ticker,
        }
    }
}

impl<'de> Deserialize<'de> for StockRatingResponse {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(d)?;
        let rated = value
            .get("rated")
            .and_then(serde_json::Value::as_bool)
            .ok_or_else(|| D::Error::custom("rating response has no boolean `rated` field"))?;
        if rated {
            crate::de::model::<StockRating>(&value)
                .map(StockRatingResponse::Rated)
                .map_err(D::Error::custom)
        } else {
            crate::de::model::<StockNotRated>(&value)
                .map(StockRatingResponse::NotRated)
                .map_err(D::Error::custom)
        }
    }
}

impl Serialize for StockRatingResponse {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            StockRatingResponse::Rated(r) => r.serialize(s),
            StockRatingResponse::NotRated(r) => r.serialize(s),
        }
    }
}

/// Query parameters for `client.trackers().get()`. Each is optional and provider-specific;
/// keys added with [`param`](Self::param) are passed through as query parameters.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct TrackerGetParams {
    /// Which universe a scoped tracker returns, e.g. `"nasdaq100"` for `market-heatmap`. A
    /// value the tracker does not serve fails with an API error whose code is
    /// `"invalid_scope"`.
    pub scope: Option<String>,
    /// For the institution rankings: overrides the default filer-category filter. Pass `""`
    /// to open the universe across all categories.
    pub category: Option<String>,
    /// Narrows a tracker that declares `filters`, in the wire form `key:value,key:value`
    /// (`"state:TX,category:local"`). Build it with [`filter`](Self::filter) from pairs, or
    /// [`filter_raw`](Self::filter_raw) from the wire string. An unknown key or value, or a
    /// filter on a tracker with none, fails with HTTP 400 and code `"invalid_filter"`.
    pub filter: Option<String>,
    /// Other provider-specific parameters, sent as given.
    pub params: Vec<(String, String)>,
}

impl TrackerGetParams {
    /// No parameters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `scope`.
    pub fn scope(mut self, value: impl Into<String>) -> Self {
        self.scope = Some(value.into());
        self
    }

    /// Sets `category`.
    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    /// Sets `filter` from key and value pairs, keeping their order: `[("state", "TX"),
    /// ("category", "local")]` is sent as `state:TX,category:local`.
    pub fn filter<I, K, V>(mut self, pairs: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let wire: Vec<String> = pairs
            .into_iter()
            .map(|(k, v)| format!("{}:{}", k.as_ref(), v.as_ref()))
            .collect();
        self.filter = Some(wire.join(","));
        self
    }

    /// Sets `filter` to a wire string such as `"state:TX,category:local"`, sent unchanged.
    pub fn filter_raw(mut self, value: impl Into<String>) -> Self {
        self.filter = Some(value.into());
        self
    }

    /// Adds another provider-specific query parameter.
    pub fn param(mut self, key: impl Into<String>, value: impl ToString) -> Self {
        self.params.push((key.into(), value.to_string()));
        self
    }

    pub(crate) fn to_query(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        if let Some(v) = &self.scope {
            out.push(("scope".to_owned(), v.clone()));
        }
        if let Some(v) = &self.category {
            out.push(("category".to_owned(), v.clone()));
        }
        if let Some(v) = &self.filter {
            out.push(("filter".to_owned(), v.clone()));
        }
        out.extend(self.params.iter().cloned());
        out
    }
}

impl ChartData {
    /// The API returns a bare list of points; the client wraps it with the ticker and the
    /// timeframe asked for (`"1M"` when none was, the server's default).
    pub(crate) fn normalized(ticker: &str, timeframe: String, data: Vec<ChartDataPoint>) -> Self {
        ChartData {
            ticker: ticker.to_owned(),
            timeframe: Some(timeframe),
            data,
            extra: serde_json::Map::new(),
        }
    }
}

/// Fill the legacy `name` from the fields the API actually sends. The detailed stock lists
/// return `simpleName` and `companyName` and have never sent `name`.
pub(crate) fn with_legacy_name(mut rows: Vec<StockDetail>) -> Vec<StockDetail> {
    for row in &mut rows {
        if row.name.as_deref().is_none_or(str::is_empty) {
            row.name = if row.simple_name.as_deref().is_some_and(|s| !s.is_empty()) {
                row.simple_name.clone()
            } else {
                row.company_name.clone()
            };
        }
    }
    rows
}
