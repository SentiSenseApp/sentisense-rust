//! The stock and ETF screener.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// One selectable value of an `ENUM` screener field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerFieldOption {
    /// The number a filter carries for this reading.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Display copy.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One filterable field from `client.screener().fields()`.
///
/// Build a filter UI from this rather than hardcoding the field list, and new
/// fields appear without an SDK release.
///
/// `type` is `"NUMBER"`, `"ENUM"` or `"STRING"`:
///
/// - `NUMBER` takes a scalar `value` and the comparison ops in `ops`.
/// - `ENUM` is an ordinal with a fixed set of readings; `options` carries them
///   and `ops` is `["EQ"]`.
/// - `STRING` (ETF universe only) takes `IN` / `NOT_IN` against `values`, which
///   is populated from the live universe rather than a static list, so pickers
///   stay current.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerFieldDescriptor {
    /// The name a filter's `fieldName` carries, e.g. `"SENTI_SCORE_7D"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The API's `label` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// UI grouping, e.g. `"Sentiment"`, `"Analyst"`, `"Technical"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    ///
    /// Known values include `"NUMBER"`, `"ENUM"`, `"STRING"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// e.g. `"SCORE"`, `"PERCENT"`, `"USD"`. `null` on unitless fields.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The API's `ops` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub ops: Vec<String>,
    /// The API's `sortable` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sortable: Option<bool>,
    /// Suggested input step for a numeric control.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    /// The API's `placeholder` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// The API's `description` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `ENUM` fields only; `null` otherwise.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub options: Vec<ScreenerFieldOption>,
    /// Thresholds worth offering as one-tap presets. On the SentiSense Score
    /// fields these are the band edges (5, 13, 23).
    #[serde(default, deserialize_with = "crate::de::field")]
    pub quick_values: Vec<String>,
    /// `STRING` fields only, populated from the live universe; `null` otherwise.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub values: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Both field catalogs, returned by `client.screener().fields()`.
///
/// `stock` backs `client.screener().run()`; `etf` backs `client.screener().run_etfs()`. The
/// two universes do not share a field vocabulary, so a name from one is not
/// valid in the other.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerFieldCatalog {
    /// The API's `stock` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub stock: Vec<ScreenerFieldDescriptor>,
    /// The API's `etf` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub etf: Vec<ScreenerFieldDescriptor>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One filter leg. Filters are ANDed together; there is no OR, so run two
/// screens and merge.
///
/// Identify the field with `fieldName`. The curated plans from
/// `client.screener().screens()` use the older `field` key instead, and both are
/// accepted on the way in, so read either when inspecting a plan you did not
/// build yourself.
///
/// Numeric ops take `value`; `IN` / `NOT_IN` take `values` and are only
/// meaningful on the ETF universe's string fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerFilter {
    /// The API's `fieldName` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_name: Option<String>,
    /// Legacy field key, as emitted by the curated screens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    ///
    /// Known values: `"GTE"`, `"LTE"`, `"GT"`, `"LT"`, `"EQ"`, `"NEQ"`, `"IN"`, `"NOT_IN"`.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub op: String,
    /// The API's `value` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// The API's `values` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ScreenerFilter {
    /// A value with the required `op` set and every optional field unset.
    pub fn new(op: impl Into<String>) -> Self {
        Self {
            op: op.into(),
            field_name: None,
            field: None,
            value: None,
            values: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `fieldName`.
    pub fn field_name(mut self, value: impl Into<String>) -> Self {
        self.field_name = Some(value.into());
        self
    }

    /// Sets `field`.
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    /// Sets `value`.
    pub fn value(mut self, value: impl Into<f64>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets `values`.
    pub fn values<I, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<String>,
    {
        self.values = Some(values.into_iter().map(Into::into).collect());
        self
    }
}

/// Sort spec. Nulls sort last regardless of direction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerSort {
    /// The API's `fieldName` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_name: Option<String>,
    /// Legacy field key, as emitted by the curated screens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    ///
    /// Known values: `"ASC"`, `"DESC"`.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub dir: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ScreenerSort {
    /// A value with the required `dir` set and every optional field unset.
    pub fn new(dir: impl Into<String>) -> Self {
        Self {
            dir: dir.into(),
            field_name: None,
            field: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `fieldName`.
    pub fn field_name(mut self, value: impl Into<String>) -> Self {
        self.field_name = Some(value.into());
        self
    }

    /// Sets `field`.
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }
}

/// A filter and sort plan. The same shape works for both universes; the endpoint
/// you call decides which one runs, so `universe` on a plan you pass in is a
/// no-op.
///
/// `limit` is deliberately not on this object: it rides next to the plan on the
/// request, because a plan is a stored object and paging is a transport concern.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerPlan {
    ///
    /// Known values: `"STOCK"`, `"ETF"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub universe: Option<String>,
    /// The conditions to match. Empty on a curated screen that only sorts, such as "Top volume".
    #[serde(default, deserialize_with = "crate::de::field")]
    pub filters: Vec<ScreenerFilter>,
    /// The API's `sort` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ScreenerSort>,
    /// Present on curated plans; ignored on execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// Present on curated plans; ignored on execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ScreenerPlan {
    /// A value with the required `filters` set and every optional field unset.
    pub fn new(filters: Vec<ScreenerFilter>) -> Self {
        Self {
            filters,
            universe: None,
            sort: None,
            intent: None,
            summary: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `universe`.
    pub fn universe(mut self, value: impl Into<String>) -> Self {
        self.universe = Some(value.into());
        self
    }

    /// Sets `sort`.
    pub fn sort(mut self, value: impl Into<ScreenerSort>) -> Self {
        self.sort = Some(value.into());
        self
    }

    /// Sets `intent`.
    pub fn intent(mut self, value: impl Into<String>) -> Self {
        self.intent = Some(value.into());
        self
    }

    /// Sets `summary`.
    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }
}

/// A curated screen from `client.screener().screens()`.
///
/// `plan` round-trips straight back into `client.screener().run()` (or
/// `client.screener().run_etfs()` when `plan.universe === "ETF"`), so a curated screen
/// is both a ready-made query and a worked example of the plan shape.
///
/// `id` is stable and safe to persist. `name` and `summary` are display copy and
/// may be revised. Two conventions in the names are load-bearing: `+` means both
/// conditions hold, `vs` means the two sides disagree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FeaturedScreen {
    /// The API's `id` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub id: String,
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The API's `summary` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The API's `plan` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<ScreenerPlan>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Envelope returned by `client.screener().screens()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerScreensResponse {
    /// The API's `screens` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub screens: Vec<FeaturedScreen>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One matching stock. Every row carries the full field set rather than only the
/// fields you filtered on, so you can sort or post-process client side without a
/// second call. A field with no data for that ticker is `null`, and a row
/// missing the field you filtered on never matches in either direction.
///
/// `sentiSenseScore7D` / `sentiSenseScore1M` are the SentiSense Score, not
/// sentiment polarity: unbounded, banded at 5 / 13 / 23 either side of zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerRow {
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// 7-day average SentiSense Score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senti_sense_score7_d: Option<f64>,
    /// 1-month average SentiSense Score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senti_sense_score1_m: Option<f64>,
    /// True when the 7-day Score window holds fewer than 10 directional mentions (bullish plus
    /// bearish). It does not change the Score and is not filterable. Absent when sample metadata
    /// is unavailable.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senti_sense_score7_d_thin_sample: Option<bool>,
    /// Same as `sentiSenseScore7DThinSample` for the 30-day Score, at fewer than 20 directional mentions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senti_sense_score1_m_thin_sample: Option<bool>,
    /// 7-day Score minus the 1-month baseline; positive means strengthening.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_change7_d: Option<f64>,
    /// Side of the neutral band the 7-day Score sits on: `1` / `0` / `-1`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment_direction: Option<f64>,
    /// The API's `socialDominance` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_dominance: Option<f64>,
    /// The API's `mentionShare` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_share: Option<f64>,
    /// The API's `mentionVelocity` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_velocity: Option<f64>,
    /// Mentions over the last 3 complete New York days, the newer count `mentionVelocity`
    /// compares. `None` for a stock with no mention history (or from a server older than the
    /// field), `Some(0)` for one with history but no mentions in the window.
    #[serde(
        rename = "mentionsLast3D",
        default,
        deserialize_with = "crate::de::opt_i64"
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions_last3_d: Option<i64>,
    /// Mentions over the 3 days before those. `mentionVelocity` is `None` when this is below
    /// 10. Neither count is filterable.
    #[serde(
        rename = "mentionsPrior3D",
        default,
        deserialize_with = "crate::de::opt_i64"
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions_prior3_d: Option<i64>,
    /// The API's `dominanceChange` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dominance_change: Option<f64>,
    /// USD.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<i64>,
    /// The API's `currentPrice` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `changePercent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// The API's `change` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// The API's `volume` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// The API's `week52High` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week52_high: Option<f64>,
    /// The API's `week52Low` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week52_low: Option<f64>,
    /// Signed-negative percent below the 52-week high.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct_off52w_high: Option<f64>,
    /// Signed-positive percent above the 52-week low.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct_off52w_low: Option<f64>,
    /// Share of rating analysts saying buy, 0..100. Higher is more bullish.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst_buy_ratio_pct: Option<f64>,
    /// The API's `analystTargetUpsidePct` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst_target_upside_pct: Option<f64>,
    /// The API's `analystCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst_count: Option<i64>,
    /// The API's `analystRatingMomentum30D` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst_rating_momentum30_d: Option<f64>,
    /// Vendor 1-to-5 scale. **INVERTED: 1.0 is strong buy.**
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyst_rating_mean: Option<f64>,
    /// The API's `pctOff200dMa` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct_off200d_ma: Option<f64>,
    /// The API's `pctOff50dMa` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct_off50d_ma: Option<f64>,
    /// Ordinal: `1` golden cross, `-1` death cross, `0` neither.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ma_cross_state: Option<f64>,
    /// The API's `return1M` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return1_m: Option<f64>,
    /// The API's `return3M` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return3_m: Option<f64>,
    /// The API's `return6M` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return6_m: Option<f64>,
    /// The API's `return1Y` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return1_y: Option<f64>,
    /// The API's `volatility30D` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volatility30_d: Option<f64>,
    /// Daily Score values for the last 7 days, oldest first.
    #[serde(default, deserialize_with = "crate::de::series")]
    pub sentisense_score_bars7_d: Vec<f64>,
    /// Weekly-grouped Score values across the last 30 days, oldest first.
    #[serde(default, deserialize_with = "crate::de::series")]
    pub sentisense_score_bars30_d: Vec<f64>,
    /// Daily closes for the last 30 days, oldest first.
    #[serde(default, deserialize_with = "crate::de::series")]
    pub price_sparkline30_d: Vec<f64>,
    /// Epoch seconds: when the row's snapshot was built. For the price's age read `priceAsOf`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<i64>,
    /// When the market data behind `currentPrice`, `change` and `changePercent` is from, epoch
    /// **milliseconds**: the same field and unit as `priceAsOf` on the quote endpoints. `null`
    /// outside regular hours, on a previous-close fallback, and when no quote was available, so
    /// read `null` as unknown rather than fresh. Absent on responses from before the field
    /// shipped.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_as_of: Option<i64>,
    /// SentiSense Rating letter, `"A"` to `"F"`. `null` for an unrated stock.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating_letter: Option<String>,
    /// The graded 0-100 Rating score a Rating sort orders by. `null` when unrated.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating_score: Option<f64>,
    /// The 0-100 rank among the stocks rated that day, before risk adjustments. `null` when unrated.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating_percentile: Option<f64>,
    /// IV rank, 0-100: where implied volatility sits in its own trailing one-year range. End of
    /// day, from the nightly options board; `optionsAsOf` says which session. `null` when the
    /// stock has no reading; absent on responses from before the field shipped.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv_rank1y: Option<f64>,
    /// Put volume divided by call volume in that session. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol: Option<f64>,
    /// Percentile, 0-100, of `pcVol` against the stock's own trailing year. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol_pctl1y: Option<f64>,
    /// Percentile, 0-100, of the 25-delta skew against the stock's own trailing year. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skew25d_pctl1y: Option<f64>,
    /// Composite 0-100 options interest score; `null` when unscored. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_interest_score: Option<f64>,
    /// Dollar premium of the session's largest unusual contract; `null` when there was none. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_unusual_premium: Option<f64>,
    /// Options-implied 90% expected move over 20 trading sessions as a **fraction** of price
    /// (`0.2` is 20%), the same number as `expectedMove20d` on the options endpoints. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move20d: Option<f64>,
    /// ISO date (`YYYY-MM-DD`) of the session the options values are from. `null` when no valid
    /// options overview row was joined for the ticker; individual readings may still be `null` when
    /// the date is present.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_as_of: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One matching fund.
///
/// The two Score readings answer different questions.
/// `constituentsWeightedSentisense` is the holdings-weighted SentiSense Score
/// across what the fund actually owns, which is usually the one you want;
/// `directSentisense` is the Score from chatter about the fund ticker itself,
/// which on a broad index fund is mostly macro noise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfScreenerRow {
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
    /// The API's `issuer` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    /// The API's `assetClass` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<String>,
    /// The API's `trackedIndex` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracked_index: Option<String>,
    /// AUM in USD.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<i64>,
    /// Percent points: `0.09` means 0.09%.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expense_ratio: Option<f64>,
    /// The API's `currentPrice` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_price: Option<f64>,
    /// The API's `changePercent` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// The API's `priceChange` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_change: Option<f64>,
    /// The API's `volume` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// The API's `week52High` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week52_high: Option<f64>,
    /// The API's `week52Low` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week52_low: Option<f64>,
    /// The API's `pctOff52wHigh` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct_off52w_high: Option<f64>,
    /// The API's `pctOff52wLow` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct_off52w_low: Option<f64>,
    /// The API's `weightedAnalystUpside` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_analyst_upside: Option<f64>,
    /// The API's `weightedConsensusLabel` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_consensus_label: Option<String>,
    /// The API's `weightedInsiderNet30d` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_insider_net30d: Option<i64>,
    /// The API's `weightedInsiderNet90d` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_insider_net90d: Option<i64>,
    /// Holdings-weighted SentiSense Score across the fund's constituents.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub constituents_weighted_sentisense: Option<f64>,
    /// SentiSense Score from chatter about the fund ticker itself.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_sentisense: Option<f64>,
    /// How much of the fund's weight had constituent data behind the weighted Score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight_covered_pct: Option<f64>,
    /// The API's `holdingsCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holdings_count: Option<i64>,
    /// The API's `totalKnownHoldings` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_known_holdings: Option<i64>,
    /// `true` when the holdings set behind the aggregates is incomplete.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial: Option<bool>,
    /// Epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<i64>,
    /// IV rank, 0-100: where implied volatility sits in its own trailing one-year range. End of
    /// day, from the nightly options board; `optionsAsOf` says which session. `null` when the
    /// fund has no reading; absent on responses from before the field shipped.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv_rank1y: Option<f64>,
    /// Put volume divided by call volume in that session. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol: Option<f64>,
    /// Percentile, 0-100, of `pcVol` against the fund's own trailing year. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol_pctl1y: Option<f64>,
    /// Percentile, 0-100, of the 25-delta skew against the fund's own trailing year. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skew25d_pctl1y: Option<f64>,
    /// Composite 0-100 options interest score; `null` when unscored. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_interest_score: Option<f64>,
    /// Dollar premium of the session's largest unusual contract; `null` when there was none. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_unusual_premium: Option<f64>,
    /// Options-implied 90% expected move over 20 trading sessions as a **fraction** of price
    /// (`0.2` is 20%), the same number as `expectedMove20d` on the options endpoints. End of day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move20d: Option<f64>,
    /// ISO date (`YYYY-MM-DD`) of the session the options values are from. `null` when no valid
    /// options overview row was joined for the ticker; individual readings may still be `null` when
    /// the date is present.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_as_of: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Request body for both execute endpoints.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerExecuteOptions {
    /// The API's `plan` value.
    pub plan: ScreenerPlan,
    /// Optional ticker subset. Omit to screen the whole tracked universe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tickers: Option<Vec<String>>,
    /// Rows to return. Defaults to 100 server-side, caps at 500.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl ScreenerExecuteOptions {
    /// A value with the required `plan` set and every optional field unset.
    pub fn new(plan: impl Into<ScreenerPlan>) -> Self {
        Self {
            plan: plan.into(),
            tickers: None,
            limit: None,
        }
    }

    /// Sets `tickers`.
    pub fn tickers<I, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<String>,
    {
        self.tickers = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Stock screen results.
///
/// `matched` is how many rows the plan matched *before* `limit` was applied, so
/// truncation is visible: when `matched` exceeds `limit` you are looking at the
/// top slice under the plan's sort, not the whole answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScreenerExecuteResponse {
    /// The API's `results` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub results: Vec<ScreenerRow>,
    /// The API's `matched` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched: Option<i64>,
    /// The API's `limit` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// ETF screen results. Same envelope; `matched` is the pre-limit count.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EtfScreenerExecuteResponse {
    /// The API's `results` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub results: Vec<EtfScreenerRow>,
    /// The API's `matched` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched: Option<i64>,
    /// The API's `limit` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
