//! The SentiSense Rating.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// One graded deduction applied to a rated stock's score.
///
/// A condition is graded rather than binary, so `points` is the share of the 12-point
/// maximum this one actually cost. Only active conditions appear, and `penaltyPoints` is
/// the sum of these.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RiskAdjustment {
    /// Which condition, by the same key `riskConditions` reports.
    ///
    /// Known values: `"thin_coverage"`, `"weak_dimension"`, `"unprofitable"`, `"no_fundamentals"`, `"high_leverage"`, `"unseasoned_listing"`, `"small_market_cap"`, `"thin_liquidity"`, `"extended_price"`, `"insider_selling"`, `"institutional_outflow"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    /// Points deducted, to one decimal, up to 12 for a single condition.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One constituent leg behind a dimension's percentile.
///
/// Only the smart-money dimension carries legs today; every other dimension omits the field
/// entirely, so an absent `subLegs` means "this dimension has no legs", never "the legs were
/// all zero".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RatingSubLeg {
    /// Stable snake_case identifier, e.g. `"inst_13f"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The API's `label` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The leg's natural-scale reading. `null` when the leg had no data.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<f64>,
    /// `"%"` for a percentage, `"ratio"` for a scale-free balance.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One of the seven dimensions the composite is blended from.
///
/// **All seven always arrive, in a fixed order, whether or not they had data.** An absent
/// dimension is a full row with `present` false and a `null` percentile; the server never
/// drops it, precisely so a client cannot mistake a gap for a five-dimension rating. Read
/// `present` before reading `percentile`, and never substitute zero for a `null`: zero is the
/// bottom of the cross-section, absence is not a position on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RatingDimension {
    ///
    /// Known values: `"crowd"`, `"smart_money"`, `"options"`, `"analysts"`, `"fundamentals"`, `"earnings"`, `"technicals"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Display label, owned by the API so every surface agrees on the wording.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The dimension's cross-sectional rank, 0 to 100. `null` when absent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentile: Option<f64>,
    /// The natural-scale reading behind the percentile, when the dimension has one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<f64>,
    /// What `raw` means and in what unit, e.g. `"Operating margin, percent"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_label: Option<String>,
    /// Whether this dimension had data for this stock.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub present: Option<bool>,
    /// Constituent legs, currently smart-money only. Absent on every other dimension.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub sub_legs: Vec<RatingSubLeg>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One anomaly flag evaluated alongside the rating.
///
/// Flags are informational and never move the composite. A flag the run could not evaluate is
/// absent from the list rather than reported inactive, so present-and-false and absent stay
/// distinguishable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RatingFlag {
    /// Stable snake_case identifier, e.g. `"unusual_options_flow"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The API's `label` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The API's `active` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The fields both rating shapes carry, graded or not.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RatingBase {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The stock's ontology id, e.g. `"kb/company/1"`. Addresses the metrics time series
    /// without a second lookup.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_entity_id: Option<String>,
    /// The New York calendar day this answer describes, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Always all seven, in a fixed order, absent ones with `present` false.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub dimensions: Vec<RatingDimension>,
    /// The API's `flags` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub flags: Vec<RatingFlag>,
    /// The standard financial disclaimer. Display it alongside the grade.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disclaimer: Option<String>,
    /// The company the ticker resolved to. Absent when the ontology holds no name for it.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Present while the Rating is in Beta: the response shape is stable, but a stock's score can
    /// shift between `methodologyVersion` values. The field disappears when the Beta ends, so
    /// treat it as optional.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beta_notice: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A stock that has a grade for `asOf`.
///
/// `score`, `bucketLetter`, `riskConditions`, `riskAdjustments` and `penaltyPoints` arrive
/// from the next API deploy onward and are optional here because a response served before
/// then omits them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockRating {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The stock's ontology id, e.g. `"kb/company/1"`. Addresses the metrics time series
    /// without a second lookup.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_entity_id: Option<String>,
    /// The New York calendar day this answer describes, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Always all seven, in a fixed order, absent ones with `present` false.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub dimensions: Vec<RatingDimension>,
    /// The API's `flags` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub flags: Vec<RatingFlag>,
    /// The standard financial disclaimer. Display it alongside the grade.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disclaimer: Option<String>,
    /// The company the ticker resolved to. Absent when the ontology holds no name for it.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Present while the Rating is in Beta: the response shape is stable, but a stock's score can
    /// shift between `methodologyVersion` values. The field disappears when the Beta ends, so
    /// treat it as optional.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beta_notice: Option<String>,
    /// The API's `rated` value.
    pub rated: bool,
    /// The headline number, 0 to 100 with one decimal, and the number `letter` is the band
    /// of: `score` is `percentile` minus the sum of every `riskAdjustments[].points`, floored at 10
    /// when fewer than five dimensions are available and at 0 otherwise. Absent on a
    /// response served before this field shipped.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// `"A"`, `"B"`, `"C"`, `"D"` or `"F"`: the band `score` falls in, at edges 90, 70, 30
    /// and 10. Served as stored, so read it rather than deriving your own edges. Deriving
    /// it from `percentile` disagrees with the API for every stock carrying a risk
    /// condition.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letter: Option<String>,
    /// The band `percentile` alone would fall in, so a difference from `letter` is exactly
    /// what the risk conditions cost. Absent on a response served before this field
    /// shipped.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket_letter: Option<String>,
    /// Rank of `composite` among the day's rated stocks, 0 to 100. This stays the true rank
    /// of the blended signals: the risk conditions are subtracted from `score`, never here.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentile: Option<f64>,
    /// The weighted blend before ranking, in [-1, +1].
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composite: Option<f64>,
    /// Which risk conditions were active. An empty array means none were, and the field is
    /// absent on a response served before it shipped.
    ///
    /// Known values: `"thin_coverage"`, `"weak_dimension"`, `"unprofitable"`, `"no_fundamentals"`, `"high_leverage"`, `"unseasoned_listing"`, `"small_market_cap"`, `"thin_liquidity"`, `"extended_price"`, `"insider_selling"`, `"institutional_outflow"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub risk_conditions: Vec<String>,
    /// The same conditions with the points each one actually cost, since a condition is
    /// graded rather than binary and can cost anything up to 12. Absent on a response
    /// served before this field shipped.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub risk_adjustments: Vec<RiskAdjustment>,
    /// The sum of `riskAdjustments` points, to one decimal: how far `score` sits below
    /// `percentile` before the floor applies. Absent on a response served before this field
    /// shipped.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalty_points: Option<f64>,
    /// How many stocks were rated that day: the rank's denominator.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rated_count: Option<i64>,
    /// The weights and floors in force when the row was written, e.g. `"2026.09-v1"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methodology_version: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A stock with no grade for `asOf`. A normal 200, not an error: ETFs and tickers outside
/// the swept universe answer this way, and the composition still arrives so a card can render.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StockNotRated {
    /// The API's `ticker` value.
    pub ticker: String,
    /// The stock's ontology id, e.g. `"kb/company/1"`. Addresses the metrics time series
    /// without a second lookup.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_entity_id: Option<String>,
    /// The New York calendar day this answer describes, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Always all seven, in a fixed order, absent ones with `present` false.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub dimensions: Vec<RatingDimension>,
    /// The API's `flags` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub flags: Vec<RatingFlag>,
    /// The standard financial disclaimer. Display it alongside the grade.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disclaimer: Option<String>,
    /// The company the ticker resolved to. Absent when the ontology holds no name for it.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Present while the Rating is in Beta: the response shape is stable, but a stock's score can
    /// shift between `methodologyVersion` values. The field disappears when the Beta ends, so
    /// treat it as optional.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beta_notice: Option<String>,
    /// The API's `rated` value.
    pub rated: bool,
    /// Why there is no grade.
    ///
    /// Known values: `"stale"`, `"not_rated_today"`, `"insufficient_dimensions"`, `"insufficient_coverage_weight"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// How many of the seven dimensions had data.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions_present: Option<i64>,
    /// Which dimensions had data, by `key`.
    ///
    /// Known values: `"crowd"`, `"smart_money"`, `"options"`, `"analysts"`, `"fundamentals"`, `"earnings"`, `"technicals"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub present_dimensions: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
