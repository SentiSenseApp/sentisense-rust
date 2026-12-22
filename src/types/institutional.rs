//! Institutional 13F holdings and flows.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Returned by `client.institutional().quarters()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Quarter {
    /// The API's `value` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// The API's `label` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The API's `reportDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// True while this quarter's 13F filing window is still open: through the effective SEC
    /// filing deadline day in New York, which is 45 days after quarter end rolled past
    /// weekends and federal holidays.
    ///
    /// Read it before you pick a quarter to query. The list leads with the current quarter, so
    /// the newest entry is pending for six weeks of every quarter, and a holders request against
    /// a pending quarter answers `200` with few rows or none: correct server behaviour, and
    /// indistinguishable from "this stock has no institutional owners" unless you checked here
    /// first. For a complete picture take the newest quarter with `pending` false.
    ///
    /// The API sends the key on every row.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending: Option<bool>,
    /// True from the New York calendar day after the effective SEC filing deadline. It does
    /// not certify that every institution filed.
    ///
    /// The API sends the key on every row.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ownership_eligible: Option<bool>,
    /// ISO date (New York calendar day) on which the quarter becomes eligible: the day after
    /// the effective filing deadline.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ownership_eligible_at: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Part of [`InstitutionalFlows`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionalFlow {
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
    /// The API's `totalSharesBought` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_shares_bought: Option<i64>,
    /// The API's `totalSharesSold` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_shares_sold: Option<i64>,
    /// The API's `netSharesChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_shares_change: Option<i64>,
    /// The API's `newPositions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_positions: Option<i64>,
    /// The API's `increasedPositions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub increased_positions: Option<i64>,
    /// The API's `decreasedPositions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decreased_positions: Option<i64>,
    /// The API's `soldOutPositions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sold_out_positions: Option<i64>,
    /// The API's `indexFundNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index_fund_net_change: Option<i64>,
    /// The API's `hedgeFundNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hedge_fund_net_change: Option<i64>,
    /// Net share change contributed by each remaining filer category this quarter.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activist_net_change: Option<i64>,
    /// The API's `pensionNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pension_net_change: Option<i64>,
    /// The API's `bankNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_net_change: Option<i64>,
    /// The API's `insuranceNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_net_change: Option<i64>,
    /// The API's `mutualFundNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mutual_fund_net_change: Option<i64>,
    /// The API's `sovereignWealthNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sovereign_wealth_net_change: Option<i64>,
    /// The API's `endowmentNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endowment_net_change: Option<i64>,
    /// The API's `conglomerateNetChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conglomerate_net_change: Option<i64>,
    /// The API's `activistActivity` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activist_activity: Option<bool>,
    /// The API's `reportDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Quarterly average closing price used to weight the dollar flow.
    /// Null when no price is cached for this (quarter, ticker) yet.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_close_price: Option<f64>,
    /// Dollar-weighted net flow: `netSharesChange × avgClosePrice`. 0 when
    /// `avgClosePrice` is missing, so fall back to displaying `netSharesChange`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dollar_flow_usd: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.institutional().activists()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Holder {
    /// The API's `filerCik` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_cik: Option<String>,
    /// The API's `filerName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_name: Option<String>,
    /// The API's `filerCategory` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_category: Option<String>,
    /// The API's `shares` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<i64>,
    /// The API's `valueUsd` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_usd: Option<i64>,
    /// What the holder did over the quarter: `"NEW"`, `"INCREASED"`, `"DECREASED"`,
    /// `"SOLD_OUT"` or `"UNCHANGED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_type: Option<String>,
    /// The API's `sharesChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_change: Option<i64>,
    /// The API's `sharesChangePct` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_change_pct: Option<f64>,
    /// This holder's shares as a percent of the response's `sharesOutstanding`. Absent when
    /// that count is.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct_of_class_outstanding: Option<f64>,
    /// URL slug for this filer, to pass straight to
    /// `institutional().institution_detail()`. Null when the filer has no curated
    /// institution page, so check it before building a link.
    ///
    /// The API sends the key on every holder row.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_slug: Option<String>,
    /// Number of SEC filer CIKs rolled up into this row, when the row aggregates a
    /// multi-filer manager. Null for a single-CIK filer, which is the common case, so
    /// read it as "1 or unknown" rather than zero.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cik_count: Option<i64>,
    /// Whether this row's quarter-over-quarter change is backed by a complete comparison.
    /// Only `AVAILABLE` supports a change claim for this holder; the legacy change fields
    /// (`changeType`, `sharesChange`, `sharesChangePct`) can still be present under the other
    /// statuses. Check it per row: a holder can be `AVAILABLE` while the response-level
    /// `TickerHolders.comparisonStatus` summary reads incomplete.
    ///
    /// Known values include `"AVAILABLE"`, `"PRIOR_QUARTER_UNAVAILABLE"`, `"INCOMPLETE_INPUT"`, `"INCOMPLETE_FAMILY_COVERAGE"`, `"UNAVAILABLE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_status: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One new or increased stake reported by an activist investor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ActivistPosition {
    /// The investor's SEC number.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_cik: Option<String>,
    /// The investor's name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_name: Option<String>,
    /// The company's ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The company's name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Shares held.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<i64>,
    /// Value of the position in US dollars.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_usd: Option<i64>,
    /// `"NEW"` or `"INCREASED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_type: Option<String>,
    /// Change in shares over the quarter.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_change: Option<i64>,
    /// Change in percent; 0 for a new position.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_change_pct: Option<f64>,
    /// Day the 13F was filed, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filed_date: Option<String>,
    /// Last day of the reported quarter, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// How `institutional().holders()` chose the quarter it answered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OwnershipSelection {
    /// `EXPLICIT` when the request named a `reportDate`, `DEFAULT` when the server chose.
    ///
    /// Known values include `"DEFAULT"`, `"EXPLICIT"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// `settled` once the quarter's filing deadline has passed, `filing` before that.
    ///
    /// Known values include `"settled"`, `"filing"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Identifier of the quarter-selection rule, e.g. `"v2-sec-deadline-next-day"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_version: Option<String>,
    /// The newest eligible quarter across the market (ISO date).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_default_report_date: Option<String>,
    /// True when this response is for an older quarter than `marketDefaultReportDate`. An
    /// explicit `reportDate` is still the quarter you asked for.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_stale_for_market: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A newer quarter that is still filing for this ticker, reported beside the selected
/// quarter rather than mixed into its holder rows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EarlyFilers {
    /// Quarter end of the filing quarter (ISO date).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Always `filing`.
    ///
    /// Known values include `"filing"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Holder families with a positive position in this ticker so far.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_count: Option<i64>,
    /// Distinct filers that have reported for the newer quarter, market-wide.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distinct_filer_count: Option<i64>,
    /// Distinct filers in the selected settled quarter, market-wide, as a baseline.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_filer_count: Option<i64>,
    /// Share of this ticker's selected-quarter institutional value held by filers confirmed
    /// to have filed for the newer quarter, including filers that have since exited the
    /// ticker, as a percentage. Omitted when filing presence or the baseline value is
    /// unavailable or does not reconcile.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage_pct: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A well-known institution matched against the selected quarter's full roster. Free keys
/// receive identifiers only; PRO also receives the position and change fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct NotableHolder {
    /// The API's `filerCik` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_cik: Option<String>,
    /// The API's `filerName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_name: Option<String>,
    /// URL slug for `institutional().institution_detail()`, or null when unmapped.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_slug: Option<String>,
    /// PRO only.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<i64>,
    /// PRO only.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_usd: Option<i64>,
    /// PRO only.
    ///
    /// Known values: `"NEW"`, `"INCREASED"`, `"DECREASED"`, `"SOLD_OUT"`, `"UNCHANGED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_type: Option<String>,
    /// PRO only.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_change: Option<i64>,
    /// PRO only. Omitted on a `NEW` position, which has no prior-position baseline.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_change_pct: Option<f64>,
    /// PRO only. Only `AVAILABLE` supports a quarter-change claim for this holder.
    ///
    /// Known values include `"AVAILABLE"`, `"PRIOR_QUARTER_UNAVAILABLE"`, `"INCOMPLETE_INPUT"`, `"INCOMPLETE_FAMILY_COVERAGE"`, `"UNAVAILABLE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_status: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A server-side shortlist of the quarter's significant position changes, so a caller
/// paging through thousands of rows does not have to fetch them all to find the movers.
///
/// Scoped to the whole ticker, not to the page you asked for: the same values come back
/// whatever `limit` and `offset` you send. The server picks both the threshold behind
/// `count` and the ranking behind `top`, and neither is part of the API contract, so treat
/// this as a display aid and re-derive anything you need to sort or filter on from `holders`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HolderNotableChanges {
    /// How many holders the server judged to have changed significantly this quarter.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// The shortlist itself, already ranked. Same row shape as `holders`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub top: Vec<Holder>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Institutional ownership for one ticker: the `data` payload of
/// `institutional().holders()`, which returns `PreviewResponse<TickerHolders>`. The
/// holder rows are in `holders`, so read them as `result.data.holders` (two levels down),
/// alongside ticker-level totals like `holderCount`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TickerHolders {
    /// The security this roster is for, per share class, in SentiSense's spelling. 13F filings
    /// report each share class under its own CUSIP, so `GOOG` is Alphabet's Class C roster and
    /// `GOOGL` its Class A roster. It can differ from the ticker you requested: `BRKB` gives
    /// `BRK.B`, and a recognized former ticker gives the company's current one. It is not the raw
    /// 13F key the filings are recorded under. The rosters of two share classes are separate and must not be
    /// added together as the issuer's holders.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `companyName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The quarter actually served (ISO date).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// How the quarter was chosen, and whether it trails the market's newest eligible one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<OwnershipSelection>,
    /// `AVAILABLE` when `earlyFilers` is present, `NONE` when no newer filing quarter is
    /// observed, `UNAVAILABLE` when that supplementary read failed. The selected quarter's
    /// holders are served either way.
    ///
    /// Known values include `"AVAILABLE"`, `"NONE"`, `"UNAVAILABLE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early_filers_status: Option<String>,
    /// A newer quarter still filing for this ticker. Sent only when `earlyFilersStatus` is `AVAILABLE`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early_filers: Option<EarlyFilers>,
    /// The API's `totalInstitutionalShares` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_institutional_shares: Option<i64>,
    /// The API's `totalInstitutionalValue` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_institutional_value: Option<i64>,
    /// Shares outstanding of this share class, from the latest filed count on
    /// `sharesOutstandingAsOf`. Absent when no dated count exists, as for ADRs.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_outstanding: Option<i64>,
    /// Day the `sharesOutstanding` count was read, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_outstanding_as_of: Option<String>,
    /// `totalInstitutionalShares` as a percent of `sharesOutstanding`. It can pass 100, because
    /// lender and buyer both report a lent share.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub institutional_ownership_pct: Option<f64>,
    /// Every institutional holder of this ticker for the quarter, ignoring any paging.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_count: Option<i64>,
    /// The API's `holders` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub holders: Vec<Holder>,
    /// Rows actually returned in `holders`. Sent only when you passed `limit`, so use
    /// `holders.len()` if you need a count that is always there. On the last page it is
    /// smaller than the `limit` you asked for, which is how you know to stop.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returned_count: Option<i64>,
    /// Row offset these `holders` start at, echoing the request. Sent only when you passed
    /// `limit`; the unpaged response omits it rather than sending 0.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Ticker-wide summary of the quarter's biggest position changes. Sent only when you
    /// passed `limit`, since it exists to spare a paging caller a full scan.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notable_changes: Option<HolderNotableChanges>,
    /// Well-known institutions holding a positive position, matched against the selected
    /// quarter's full roster rather than the returned page. Free keys get up to five names
    /// and identifiers; it does not expand the `holders` preview. Omitted when the
    /// full-roster lookup is unavailable; an empty array means a verified search found none.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub notable_holders: Vec<NotableHolder>,
    /// `full_roster` when `notableHolders` was checked against the quarter's full roster.
    ///
    /// Known values include `"full_roster"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notable_holders_scope: Option<String>,
    /// The immediately preceding calendar quarter targeted for share-change comparisons (ISO
    /// date). Can be present while `comparisonStatus` reads unavailable or incomplete.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_report_date: Option<String>,
    /// Conservative summary across the whole response. A holder can still carry valid
    /// changes while this reads incomplete, so check each row's
    /// `Holder.comparisonStatus`.
    ///
    /// Known values include `"AVAILABLE"`, `"PRIOR_QUARTER_UNAVAILABLE"`, `"INCOMPLETE_INPUT"`, `"INCOMPLETE_FAMILY_COVERAGE"`, `"UNAVAILABLE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_status: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The flows payload inside the response envelope: `institutional().flows()` returns
/// `PreviewResponse<InstitutionalFlows>`, so read the flows as `result.data.inflows`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionalFlows {
    /// The API's `inflows` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub inflows: Vec<InstitutionalFlow>,
    /// The API's `outflows` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub outflows: Vec<InstitutionalFlow>,
    /// Quarter these flows are for (ISO date). Populated when `reportDate` is omitted from
    /// the request so the caller knows which quarter the server defaulted to.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// True when `reportDate` is a still-open 13F filing window (within 45 days of quarter
    /// end), so only early filers are represented and the flows are partial.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_pending: Option<bool>,
    /// Distinct 13F filers represented in this quarter. Present only when `isPending`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_count: Option<i64>,
    /// Distinct filers in the latest fully-filed quarter, as a coverage baseline for a
    /// pending quarter (e.g. `filerCount` 578 of `baselineFilerCount` 8789). Present only
    /// when `isPending`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_filer_count: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.institutional().flows()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetFlowsOptions {
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetFlowsOptions {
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

/// One issuer's convertible bonds as institutions reported them on Form 13F for a quarter: a row
/// of `institutional().bond_flows()`. Positions are grouped by the issuer's equity ticker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionalBondFlow {
    /// The equity ticker the issuer's bonds are grouped under, e.g. `"ABNB"`.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub base_ticker: String,
    /// Company name; `null` when no name is on record for the issuer.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Institutional positions in this issuer's bonds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_count: Option<i64>,
    /// Total value of those positions, in US dollars.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_value: Option<i64>,
    /// Net change in shares or units held, summed across the positions.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_shares_change: Option<i64>,
    /// The bond notations held, as ONE comma-separated string on the wire, not an array: for
    /// example `"ABNB 0 03/15/26, ABNB 0.5 06/15/27"`. Split it on `", "` for a list.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bond_tickers: Option<String>,
    /// Hedge funds holding this issuer's bonds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hedge_fund_count: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One stock's call and put positions as institutions reported them on Form 13F for a quarter: a
/// row of `institutional().option_flows()`.
///
/// These are quarter-end 13F holdings, not options market activity: for options volume, open
/// interest and implied volatility, use `client.options` and `stocks().options_summary()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionalOptionFlow {
    /// Ticker of the stock the options are on.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// Company name; `null` when no name is on record for the company.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Total value of the call option positions, in US dollars.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_value: Option<i64>,
    /// Total value of the put option positions, in US dollars.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put_value: Option<i64>,
    /// Call option positions reported.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_positions: Option<i64>,
    /// Put option positions reported.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put_positions: Option<i64>,
    /// Net change in call option shares, summed across the positions.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_net_change: Option<i64>,
    /// Net change in put option shares, summed across the positions.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put_net_change: Option<i64>,
    /// Hedge funds holding options on this ticker.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hedge_fund_count: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Paging and sort options for `client.institutional().holders()`.
///
/// `limit` is the switch for the whole set: sent on its own it pages, and it is also what
/// turns on `offset`, `sortBy`, `sortDir`, and the `returnedCount` / `offset` /
/// `notableChanges` fields on the response. Send any of the others without `limit` and the
/// server ignores them and returns the full unsorted list, silently, with a 200.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetHoldersOptions {
    /// Maximum holder rows to return. Must be >= 1; values above 1000 are capped
    /// server-side. Omit to get the full, unbounded holder list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Row offset to start from. Server default is 0. Requires `limit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Sort field. Server default is `"shares"`. Requires `limit`.
    ///
    /// Known values: `"shares"`, `"valueUsd"`, `"sharesChange"`, `"sharesChangePct"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    /// Sort direction. Server default is `"desc"`. Requires `limit`.
    ///
    /// Known values: `"asc"`, `"desc"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_dir: Option<String>,
}

impl GetHoldersOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `offset`.
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `sortBy`.
    pub fn sort_by(mut self, value: impl Into<String>) -> Self {
        self.sort_by = Some(value.into());
        self
    }

    /// Sets `sortDir`.
    pub fn sort_dir(mut self, value: impl Into<String>) -> Self {
        self.sort_dir = Some(value.into());
        self
    }
}

/// Options for `client.institutional().holders_history()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetHoldersHistoryOptions {
    /// How many of the newest quarters to cover. Server default is 12; values above 20 are
    /// capped server-side, and values below 1 are rejected with a 400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarters: Option<i64>,
}

impl GetHoldersHistoryOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `quarters`.
    pub fn quarters(mut self, value: impl Into<i64>) -> Self {
        self.quarters = Some(value.into());
        self
    }
}

/// One quarter of a stock's 13F ownership history.
///
/// `holderCount` and the share and value totals roll multi-filer managers up into one holder
/// the same way `institutional().holders()` does, so a settled quarter here agrees with that
/// quarter's holders response. The flow fields repeat the `institutional().flows()`
/// arithmetic for this one ticker.
///
/// A quarter with `status` `"filing"` holds only the institutions that have filed so far, so
/// its counts and totals are partial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HoldersHistoryQuarter {
    /// Quarter end, ISO date (`YYYY-MM-DD`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Quarter id in `YYYYQN` form, e.g. `"2026Q2"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Display label, e.g. `"Q2 2026"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// `settled` once the quarter's filing deadline has passed, `filing` before.
    ///
    /// Known values include `"settled"`, `"filing"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// True while `status` is `filing`; same rule as `Quarter.pending`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending: Option<bool>,
    /// Institutional holders, with multi-filer managers counted once.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_count: Option<i64>,
    /// Shares held by all reporting institutions.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_institutional_shares: Option<i64>,
    /// Reported value of those shares, in US dollars.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_institutional_value: Option<i64>,
    /// The share class's shares outstanding as last filed on the day the quarter settles
    /// (today, while it is still filing). Absent for ADRs and other unsupported security
    /// types, when no dated per-class count exists, or when institutions report more than
    /// 150% of it, which signals a unit mismatch.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_outstanding: Option<i64>,
    /// `totalInstitutionalShares` as a percent of `sharesOutstanding` (`84.94` means 84.94%).
    /// Can pass 100 because lent shares are reported by both lender and buyer. Absent
    /// whenever `sharesOutstanding` is.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub institutional_ownership_pct: Option<f64>,
    /// Shares bought minus shares sold over the quarter, summed across filers.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_shares_change: Option<i64>,
    /// Sum of share increases across filers that added or opened a position.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_shares_bought: Option<i64>,
    /// Sum of share decreases across filers that trimmed or reported a zero position, as a
    /// positive number.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_shares_sold: Option<i64>,
    /// Filer positions opened this quarter.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_positions: Option<i64>,
    /// Filer positions added to.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub increased_positions: Option<i64>,
    /// Filer positions trimmed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decreased_positions: Option<i64>,
    /// Filers that reported this position at zero shares. A filer that leaves the position out
    /// of its filing entirely is not counted here.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sold_out_positions: Option<i64>,
    /// The quarter's average closing price, in US dollars. Absent when the quarter is unpriced.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_close_price: Option<f64>,
    /// `netSharesChange * avgClosePrice`, in US dollars. Absent when `avgClosePrice` is,
    /// never a stand-in zero.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dollar_flow_usd: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A stock's 13F ownership by quarter, newest first: the `data` payload of
/// `institutional().holders_history()`, which returns `PreviewResponse<HoldersHistory>`.
///
/// Quarters with no holdings for the security, such as those before it listed, are omitted,
/// so `quarters` can be shorter than the window you asked for and is empty for a ticker with
/// no 13F coverage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HoldersHistory {
    /// The security answered for, per share class, in SentiSense's spelling (`BRK.B`, `GOOG`).
    /// 13F filings report each share class under its own CUSIP, so `GOOG` is Alphabet's Class C
    /// and `GOOGL` its Class A. It can differ from the ticker you requested: `BRKB` gives `BRK.B`,
    /// and a recognized former ticker gives the company's current one. It is not the raw 13F key the
    /// filings are recorded under. The histories of two share classes are separate and must not be added
    /// together as the issuer's holders.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `quarters` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub quarters: Vec<HoldersHistoryQuarter>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One row of an institution detail's `holdings`.
///
/// `priorValueUsd`, `priorPortfolioWeight` and `estimatedFlowUsd` are present only when the
/// detail's `comparisonStatus` is `AVAILABLE`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionHolding {
    /// The API's `ticker` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The API's `companyName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The API's `shares` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<i64>,
    /// Position value in USD.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_usd: Option<i64>,
    /// `NEW`, `INCREASED`, `DECREASED`, `SOLD_OUT` or `UNCHANGED`.
    ///
    /// Known values include `"NEW"`, `"INCREASED"`, `"DECREASED"`, `"SOLD_OUT"`, `"UNCHANGED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_type: Option<String>,
    /// The API's `sharesChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_change: Option<i64>,
    /// The API's `sharesChangePct` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_change_pct: Option<f64>,
    /// Weight in the filer's portfolio, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portfolio_weight: Option<f64>,
    /// This ticker's value in the comparison filing; `0` for a `NEW` position.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_value_usd: Option<i64>,
    /// This ticker's weight in the comparison filing, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_portfolio_weight: Option<f64>,
    /// Estimated dollars bought (positive) or sold (negative): an estimate from two quarter-end
    /// snapshots, not a reported trade. Absent when the holding has no `changeType`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_flow_usd: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Totals over every holding that matches a filtered institution detail request, not just the
/// returned page. `priorValueUsd` and `estimatedFlowUsd` are present only when the detail's
/// `comparisonStatus` is `AVAILABLE`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionMatchTotals {
    /// The API's `count` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// The API's `valueUsd` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_usd: Option<i64>,
    /// The API's `priorValueUsd` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_value_usd: Option<i64>,
    /// The API's `estimatedFlowUsd` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_flow_usd: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Another 13F filer named on an institution detail, in `successor` and `predecessors`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionFilerRef {
    /// The filer's SEC CIK.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_cik: Option<String>,
    /// Display name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// URL slug, usable with `institution_detail()`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One long put or call leg in an institution detail's `option_positions`. One row per ticker
/// and side, so a filer holding both a put and a call on one underlying has two rows.
/// `value_usd` is the notional exposure as disclosed, not premium paid, and is left out of
/// `total_value_usd` and of every `portfolio_weight`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionOptionPosition {
    /// The underlying's ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Issuer name as disclosed on the filing.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// `"PUT"` or `"CALL"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put_call: Option<String>,
    /// Notional exposure in USD.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_usd: Option<i64>,
    /// Underlying shares the contracts represent.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<i64>,
    /// `NEW`, `INCREASED`, `DECREASED` or `UNCHANGED` vs the prior quarter's same leg.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_type: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The `data` of `client.institutional().institution_detail()`: the filer's profile, summary
/// counts and current-quarter holdings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionDetail {
    /// The API's `filerCik` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_cik: Option<String>,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The API's `urlSlug` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// The API's `filerCategory` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_category: Option<String>,
    /// Equity portfolio value in USD.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_value_usd: Option<i64>,
    /// Full row count, including synthetic SOLD_OUT rows.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holdings_count: Option<i64>,
    /// Latest report's ISO calendar day (YYYY-MM-DD).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_report_date: Option<String>,
    /// The API's `quartersTracked` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarters_tracked: Option<i64>,
    /// The API's `newPositions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_positions: Option<i64>,
    /// The API's `increasedPositions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub increased_positions: Option<i64>,
    /// The API's `decreasedPositions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decreased_positions: Option<i64>,
    /// The API's `soldOutPositions` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sold_out_positions: Option<i64>,
    /// `AVAILABLE` when the position counts and each holding's change fields compare with the
    /// immediately preceding quarter; other values mean they are not a quarter-over-quarter
    /// comparison.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_status: Option<String>,
    /// The preceding quarter used for changes (ISO date); absent when none applies.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_report_date: Option<String>,
    /// The filer that now reports this filer's 13F book (named on a 13F-NT). Absent otherwise.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub successor: Option<InstitutionFilerRef>,
    /// The filers whose books this filer took over. Absent when there are none.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub predecessors: Vec<InstitutionFilerRef>,
    /// The API's `multiCikRollup` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multi_cik_rollup: Option<bool>,
    /// The API's `childCikCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_cik_count: Option<i64>,
    /// The API's `childCiks` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub child_ciks: Vec<String>,
    /// The API's `holdings` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub holdings: Vec<InstitutionHolding>,
    /// Long put and call legs disclosed on the same 13F, largest notional first. PRO only, and
    /// absent when the filer disclosed no option legs.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub option_positions: Vec<InstitutionOptionPosition>,
    /// The API's `returnedCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returned_count: Option<i64>,
    /// The API's `offset` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// max(0, holdingsCount - soldOutPositions), for the full portfolio on every tier.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions_held: Option<i64>,
    /// Equity value of the comparison filing. Present only when `comparisonStatus` is `AVAILABLE`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_total_value_usd: Option<i64>,
    /// Positions held in the comparison filing. Present only when `comparisonStatus` is `AVAILABLE`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_positions_held: Option<i64>,
    /// Present only on a filtered page: totals over every matching holding, not just the page.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_totals: Option<InstitutionMatchTotals>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Paging, sort and filter options for `client.institutional().institution_detail()`.
///
/// Every option here only takes effect together with `limit`; send one without it and the
/// server ignores it and returns the full holdings list. A free key ignores them all and gets
/// the top 10 holdings.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetInstitutionDetailOptions {
    /// Page size, 1 to 1000. Omit for the full holdings list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Start position within the sorted holdings. Server default is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Sort field. Server default is `"valueUsd"`. `valueChangeUsd` is `valueUsd - priorValueUsd`;
    /// for `sharesChange`, `estimatedFlowUsd` and `priorValueUsd`, holdings without the field are
    /// placed last in either direction.
    ///
    /// Known values: `"valueUsd"`, `"shares"`, `"portfolioWeight"`, `"sharesChangePct"`, `"valueChangeUsd"`, `"sharesChange"`, `"estimatedFlowUsd"`, `"priorValueUsd"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    /// Sort direction. Server default is `"desc"`.
    ///
    /// Known values: `"asc"`, `"desc"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_dir: Option<String>,
    /// Keep only holdings matching these filters; values combine as a union. `"HELD"` keeps every
    /// position still held, whatever its change, including holdings without a `changeType`.
    /// An array is sent comma-joined.
    ///
    /// Known values: `"NEW"`, `"INCREASED"`, `"DECREASED"`, `"SOLD_OUT"`, `"UNCHANGED"`, `"HELD"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_type: Option<Vec<String>>,
    /// Case-insensitive match on ticker or company name, up to 100 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// Keep holdings whose `portfolioWeight` or `priorPortfolioWeight` is at least this percent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_weight: Option<f64>,
}

impl GetInstitutionDetailOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `offset`.
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `sortBy`.
    pub fn sort_by(mut self, value: impl Into<String>) -> Self {
        self.sort_by = Some(value.into());
        self
    }

    /// Sets `sortDir`.
    pub fn sort_dir(mut self, value: impl Into<String>) -> Self {
        self.sort_dir = Some(value.into());
        self
    }

    /// Sets `changeType`.
    pub fn change_type<I, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<String>,
    {
        self.change_type = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Sets `q`.
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    /// Sets `minWeight`.
    pub fn min_weight(mut self, value: impl Into<f64>) -> Self {
        self.min_weight = Some(value.into());
        self
    }
}

/// Options for `client.institutional().institution_history()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetInstitutionHistoryOptions {
    /// How many of the newest filings to return. Server default is 12; values above 40 are
    /// capped server-side, and values below 1 are rejected with a 400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarters: Option<i64>,
    /// Up to 100 tickers; adds `positions` to the response. An array is sent comma-joined. A bad
    /// symbol or more than 100 is rejected with a 400. Free keys receive positions only for the
    /// institution's ten largest holdings; other tickers are left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tickers: Option<Vec<String>>,
}

impl GetInstitutionHistoryOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `quarters`.
    pub fn quarters(mut self, value: impl Into<i64>) -> Self {
        self.quarters = Some(value.into());
        self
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
}

/// One filing's holding of one ticker, from an institution's history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionPositionPoint {
    /// Quarter end, ISO date (`YYYY-MM-DD`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// The API's `shares` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<i64>,
    /// Position value in US dollars.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_usd: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One filing of an institution's 13F book.
///
/// Fields marked "AVAILABLE only" are absent unless `comparisonStatus` is `AVAILABLE`, meaning
/// the filing compares with the immediately preceding quarter. Absent, never zero: a zero would
/// claim the institution did not trade. The flow figures are estimates from two quarter-end
/// snapshots, not reported cash flow.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionHistoryQuarter {
    /// Quarter end, ISO date (`YYYY-MM-DD`).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_date: Option<String>,
    /// Quarter id in `YYYYQN` form, e.g. `"2026Q2"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Display label, e.g. `"Q2 2026"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// `settled` once the quarter's filing deadline has passed, `filing` before.
    ///
    /// Known values include `"settled"`, `"filing"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// `AVAILABLE`, or one of the other values documented for the institution detail.
    ///
    /// Known values include `"AVAILABLE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_status: Option<String>,
    /// The preceding quarter used for the comparison; absent when none applies.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_report_date: Option<String>,
    /// Reported equity value of the filing, in US dollars.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_value_usd: Option<i64>,
    /// Equity positions held.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions_held: Option<i64>,
    /// Share of `totalValueUsd` in the ten largest positions, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top10_pct: Option<f64>,
    /// AVAILABLE only. Positions opened.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_positions: Option<i64>,
    /// AVAILABLE only. Positions added to.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub increased_positions: Option<i64>,
    /// AVAILABLE only. Positions trimmed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decreased_positions: Option<i64>,
    /// AVAILABLE only. Positions exited.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sold_out_positions: Option<i64>,
    /// AVAILABLE only. Shares added (new and increased positions) valued at this filing's prices.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bought_usd: Option<i64>,
    /// AVAILABLE only. Shares sold from positions still held, valued at this filing's prices.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trimmed_usd: Option<i64>,
    /// AVAILABLE only. Positions exited, at the previous filing's value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exited_usd: Option<i64>,
    /// AVAILABLE only. `boughtUsd - trimmedUsd - exitedUsd`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_flow_usd: Option<i64>,
    /// AVAILABLE only. The change in `totalValueUsd` since the previous filing minus `netFlowUsd`:
    /// the remainder after trading, mostly price moves. It also absorbs rounding, the different
    /// price bases of exits (previous filing) and trades (this filing), and positions whose change
    /// could not be restated.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_effect_usd: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An institution's 13F book filing by filing, newest first: the `data` payload of
/// `institutional().institution_history()`, which returns `PreviewResponse<InstitutionHistory>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionHistory {
    /// The API's `filerCik` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_cik: Option<String>,
    /// The API's `urlSlug` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub url_slug: String,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The API's `quarters` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub quarters: Vec<InstitutionHistoryQuarter>,
    /// Present only when `tickers` was requested: each ticker maps to its filings, newest first.
    /// A filing in which the institution did not hold the ticker is absent from its list.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub positions: std::collections::HashMap<String, Vec<InstitutionPositionPoint>>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A single institution summary from the discovery list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionSummary {
    /// SEC Central Index Key of the (rolled-up) institution.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cik: Option<String>,
    /// URL slug for routing to `institution_detail`.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub url_slug: String,
    /// The API's `displayName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Filer category, or null if unclassified.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filer_category: Option<String>,
    /// Total AUM in USD for the quarter (rolled-up across the filer group).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_value_usd: Option<i64>,
    /// Distinct equity tickers held this quarter (rolled-up, de-duped).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holdings_count: Option<i64>,
    /// True when this institution aggregates multiple related filer CIKs.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multi_cik_rollup: Option<bool>,
    /// Number of subsidiary filers rolled up under this institution (0 when not a rollup).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_cik_count: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The `data` payload of the institution discovery list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionList {
    /// Quarter of the AUM snapshot, e.g. `"2026Q1"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarter: Option<String>,
    /// Total institutions matching the filters, before pagination.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// The API's `offset` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// The API's `limit` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The API's `institutions` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub institutions: Vec<InstitutionSummary>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Wire envelope for the discovery list (always full, never a preview).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstitutionListResponse {
    /// The API's `isPreview` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub is_preview: bool,
    /// Wire paths omitted by the current plan, relative to the response root.
    #[serde(
        default,
        deserialize_with = "crate::de::field",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub withheld_fields: Vec<String>,
    ///
    /// Known values: `"PRO_REQUIRED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_reason: Option<String>,
    /// The API's `data` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<InstitutionList>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.institutional().list_institutions()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ListInstitutionsOptions {
    /// Filer category filter (e.g. `"HEDGE_FUND"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Minimum total AUM in USD (e.g. `10_000_000_000`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_aum_usd: Option<i64>,
    /// Page size (default 50, max 200).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Pagination offset (default 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// `"aumDesc"` (default), `"aumAsc"`, or `"nameAsc"`.
    ///
    /// Known values: `"aumDesc"`, `"aumAsc"`, `"nameAsc"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// AUM snapshot quarter as `YYYYQN` (e.g. `"2026Q1"`); defaults to latest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarter: Option<String>,
    /// Case-insensitive search on the institution's display name or URL slug (up to 100 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
}

impl ListInstitutionsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `category`.
    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    /// Sets `minAumUsd`.
    pub fn min_aum_usd(mut self, value: i64) -> Self {
        self.min_aum_usd = Some(value);
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `offset`.
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `sort`.
    pub fn sort(mut self, value: impl Into<String>) -> Self {
        self.sort = Some(value.into());
        self
    }

    /// Sets `quarter`.
    pub fn quarter(mut self, value: impl Into<String>) -> Self {
        self.quarter = Some(value.into());
        self
    }

    /// Sets `q`.
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }
}
