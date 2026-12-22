//! End-of-day options intelligence: dossiers, history, intraday series and the market radar.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// The open-interest follow-up for one contract, as carried by an aggregate's `unusualOi`
/// list: the same fields an unusual contract carries, keyed by symbol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsOiFollowUp {
    /// Exchange-style option symbol.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
    /// The API's `oiPrior` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_prior: Option<i64>,
    /// The API's `oiNext` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_next: Option<i64>,
    /// The API's `oiChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_change: Option<i64>,
    /// Net open-interest change: opened, closed, mixed, pending, or unmatched.
    ///
    /// Known values: `"opened"`, `"closed"`, `"mixed"`, `"pending"`, `"unmatched"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_confirmation: Option<String>,
    /// Open-interest observation time in UTC epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_observed_at: Option<i64>,
    /// Which chain supplied the observed open interest.
    ///
    /// Known values: `"prior_settle"`, `"settled"`, `"next_session"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_vintage: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One session's aggregate options activity for a ticker.
///
/// Every field is optional because the response omits anything it cannot compute rather than
/// sending a null, so check for presence rather than comparing against `null`. Ratio and
/// implied-volatility fields drop out first: `pcVol` is absent when call volume is zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsAggregate {
    /// Session date, ISO calendar day `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The API's `callVol` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_vol: Option<i64>,
    /// The API's `putVol` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put_vol: Option<i64>,
    /// Call open interest going into this session, counted at the previous close.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_oi: Option<i64>,
    /// Put open interest going into this session, counted at the previous close.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put_oi: Option<i64>,
    /// Put/call volume ratio.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol: Option<f64>,
    /// Put/call open-interest ratio, from the same open interest as `callOi` and `putOi`: going
    /// into this session, counted at the previous close.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_oi: Option<f64>,
    /// Volume-weighted implied volatility.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vw_iv: Option<f64>,
    /// At-the-money implied volatility, read on the listed expiry closest to 30 calendar days
    /// out, with no interpolation to a constant 30-day maturity.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atm_iv: Option<f64>,
    /// `iv25p - iv25c`: positive means puts are bid up relative to calls. Read on the same listed
    /// expiry as `atmIv`, the one closest to 30 calendar days out, with no interpolation.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skew25d: Option<f64>,
    /// Roughly 60-day and 90-day at-the-money implied volatility: the term structure.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atm_iv60: Option<f64>,
    /// The API's `atmIv90` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atm_iv90: Option<f64>,
    /// Raw 25-delta call and put implied volatilities, read on the listed expiry closest to 30
    /// calendar days out, with no interpolation.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv25c: Option<f64>,
    /// The API's `iv25p` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv25p: Option<f64>,
    /// Calibrated 90% expected move over 1 trading session, as a fraction of price, so `0.0407`
    /// is 4.07%. `k * atmIv * Math.sqrt(h / 252)` with an empirical `k` (1.48 here) fit on
    /// SentiSense's own stored option history. The 90% is a measured historical coverage rate,
    /// not a guarantee, and the range carries no direction and no price target.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1d: Option<f64>,
    /// The same calibrated 90% range over 5 trading sessions (`k` = 1.56).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move5d: Option<f64>,
    /// The same calibrated 90% range over 20 trading sessions (`k` = 1.56).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move20d: Option<f64>,
    /// One-sigma expected move over 1 trading session, `atmIv * Math.sqrt(h / 252)`: the industry
    /// convention, roughly 68% of moves, with no calibration applied.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1s1d: Option<f64>,
    /// One-sigma expected move over 5 trading sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1s5d: Option<f64>,
    /// One-sigma expected move over 20 trading sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1s20d: Option<f64>,
    /// The API's `netDelta` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_delta: Option<f64>,
    /// Estimated premium activity: session volume times the closing mark times 100, summed in
    /// USD. A valuation at the mark, not observed spending. A session completed from a secondary
    /// feed is valued at each contract's last trade instead, and keeps those values unless a
    /// complete primary chain arrives within the next four trading sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notional_vol: Option<f64>,
    /// The API's `contracts` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts: Option<i64>,
    /// Largest unusual-contract premium this session; zero when none qualified. Valued at the
    /// closing mark like `notionalVol`, so an estimate rather than money paid, and at the last
    /// trade on a session completed from a secondary feed.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_unusual_premium: Option<f64>,
    /// Premium of the session's highlight contract: the largest qualifying premium with an
    /// expiry at least one day after the session. Zero when the session was evaluated and none
    /// qualified; absent on sessions recorded before this rule existed.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_unusual_premium_ex0dte: Option<f64>,
    /// Open-interest follow-up for the session's unusual contracts, plus its highlight contract
    /// when that is not one of them. Absent until the follow-up has been read.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub unusual_oi: Vec<OptionsOiFollowUp>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Percentile context for `OptionsAggregate`, against that ticker's own trailing
/// history rather than against other tickers.
///
/// A percentile whose window holds too few observations is omitted while the baseline builds,
/// which is why a covered ticker can answer with readings and no percentiles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsContext {
    /// The API's `pcVolPctl1y` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol_pctl1y: Option<f64>,
    /// The API's `pcVolPctl5y` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol_pctl5y: Option<f64>,
    /// The API's `pcOiPctl1y` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_oi_pctl1y: Option<f64>,
    /// Where today's at-the-money implied volatility sits in its own trailing year.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv_rank1y: Option<f64>,
    /// The API's `skewPctl1y` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skew_pctl1y: Option<f64>,
    /// Percentile of this session's largest unusual premium within its trailing year, 0-100.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unusual_premium_pctl1y: Option<f64>,
    /// The API's `observations1y` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observations1y: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One open-interest concentration at a strike.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsWall {
    /// The API's `strike` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike: Option<f64>,
    /// The API's `oi` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Open-interest wall structure for the dossier's expiry, up to three walls a side.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsOiWalls {
    /// The API's `expiry` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<String>,
    /// The API's `maxPain` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pain: Option<f64>,
    /// The API's `callWalls` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub call_walls: Vec<OptionsWall>,
    /// The API's `putWalls` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub put_walls: Vec<OptionsWall>,
    /// Call open interest summed across every strike of the expiry, when present. Omitted on
    /// snapshots built before the field existed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_call_oi: Option<i64>,
    /// Put open interest summed across every strike of the expiry, when present. Omitted on
    /// snapshots built before the field existed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_put_oi: Option<i64>,
    /// Call open interest at the `maxPain` strike, when present, even when that strike is not
    /// one of the walls. `0` when no calls are open there; omitted on snapshots built before
    /// the field existed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pain_call_oi: Option<i64>,
    /// Put open interest at the `maxPain` strike, when present, even when that strike is not
    /// one of the walls. `0` when no puts are open there; omitted on snapshots built before
    /// the field existed.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pain_put_oi: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A contract whose session volume far exceeds its open interest: fresh positioning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsUnusualContract {
    /// Exchange-style option symbol, e.g. `"NVDA260821C00200000"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
    /// Side of the contract. Arrives lower case (`"call"` / `"put"`), so compare case-insensitively.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The API's `strike` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike: Option<f64>,
    /// The API's `expiry` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<String>,
    /// Days to expiry.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dte: Option<i64>,
    /// The API's `volume` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// The API's `oi` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi: Option<i64>,
    /// The API's `volOiRatio` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vol_oi_ratio: Option<f64>,
    /// Volume times the closing mark times 100: an estimate at the mark, not money paid. On a
    /// session completed from a secondary feed it is valued at the contract's last trade instead.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium: Option<f64>,
    /// The API's `oiPrior` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_prior: Option<i64>,
    /// The API's `oiNext` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_next: Option<i64>,
    /// The API's `oiChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_change: Option<i64>,
    /// Net open-interest change: opened, closed, mixed, pending, or unmatched.
    ///
    /// Known values: `"opened"`, `"closed"`, `"mixed"`, `"pending"`, `"unmatched"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_confirmation: Option<String>,
    /// Open-interest observation time in UTC epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_observed_at: Option<i64>,
    /// Which chain supplied the observed open interest.
    ///
    /// Known values: `"prior_settle"`, `"settled"`, `"next_session"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_vintage: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A ticker's row on today's intraday options board, reduced to counts and the board's own
/// clock. It carries no contract symbol, strike, price or premium.
///
/// The board is rebuilt every 15 minutes during the session from 15-minute delayed chains;
/// the contract-level board itself is in the SentiSense app, not the API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsIntradayFlow {
    /// Contracts on the ticker's row passing the unusual rule so far this session, up to 5.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unusual_count: Option<i64>,
    /// Earliest board cycle that flagged one of them, `"HH:mm ET"`. Absent when none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen_et: Option<String>,
    /// `firstSeenEt` as Unix epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen_at: Option<i64>,
    /// Percentile (0-100) of the ticker's intraday highlight contract against its own history.
    /// Present only for highlighted tickers, and absent while that history holds fewer than 60
    /// sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_pctl1y: Option<f64>,
    /// The board's snapshot time, `"HH:mm ET"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of_et: Option<String>,
    /// The same instant as Unix epoch seconds. Unlike the dossier's own `asOf`, which is an ISO
    /// date, this one is a timestamp.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<i64>,
    /// `true` while the board updates during the session, `false` once it has stopped.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    /// How far the board's chain data trails the market, in minutes.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay_minutes: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Where the intraday options board lives and who can open it. Describes the board, not the
/// data: `apiData` is `false` because its rows are app-only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsIntradayBoardCapability {
    /// `true` when the app offers the board.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// Who can open the board in the app: `"signed_in_pro"` (any signed-in PRO account) or
    /// `"power_user"` (an early-access group). New values may appear.
    ///
    /// Known values include `"signed_in_pro"`, `"power_user"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<String>,
    /// `false`: the board's rows are app-only, and the API serves only the derived fields.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_data: Option<bool>,
    /// The board's data delay, in minutes.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay_minutes: Option<i64>,
    /// The Options page in the app.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Product capabilities that ride the options responses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsCapabilities {
    /// The API's `intradayBoard` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intraday_board: Option<OptionsIntradayBoardCapability>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The options dossier for one stock or ETF, from `client.stocks().options_summary()`.
///
/// End of day, not live: it describes the latest completed session and refreshes the
/// following morning. The exception is the intraday session fields (`intradayFlow`,
/// `largePrintCount`, `largestPrintPctl`, `capabilities`), which are the same on every tier,
/// previews included, and are omitted when their source is absent: `intradayFlow` before the
/// day's first board or when the ticker has no row on it.
///
/// A FREE key that has spent its monthly dossier allowance receives the headline preview
/// instead (`isPreview` true): `asOf`, `sentiment` and six flat readings, `ivRank1y`, `atmIv`,
/// `expectedMove1d`, `pcVol`, `pcVolPctl1y` and `maxPain`, with no `latest`, `context`,
/// `oiWalls` or `unusual`. On a full dossier the six flat fields are absent and the same
/// readings live in the nested objects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsSummary {
    /// Session the dossier describes, ISO calendar day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Positioning lean for the session, roughly -1 to 1, negative for put-heavy.
    ///
    /// A number on the wire, not a label. Sampled across several tickers to confirm that,
    /// because the field name reads like it could carry a word.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment: Option<f64>,
    /// Today's aggregate.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest: Option<OptionsAggregate>,
    /// Percentiles of `latest` against this ticker's own history.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<OptionsContext>,
    /// The API's `oiWalls` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_walls: Option<OptionsOiWalls>,
    /// Top contracts by premium.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub unusual: Vec<OptionsUnusualContract>,
    /// The ticker's row on today's intraday board.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intraday_flow: Option<OptionsIntradayFlow>,
    /// Large prints for the ticker (one contract's fills clustered into a single order after the
    /// close) in the latest published prints session, up to 25; `0` when it has none.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_print_count: Option<i64>,
    /// Highest percentile (0-100) among those prints, each print's premium against the ticker's
    /// own trailing prints. Absent when none is scored.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub largest_print_pctl: Option<f64>,
    /// Where the intraday board lives and who can open it.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<OptionsCapabilities>,
    /// DELISTED marks a frozen last dossier; absent for listed or pending symbols.
    ///
    /// Known values: `"DELISTED"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_status: Option<String>,
    /// ISO day (YYYY-MM-DD) trading stopped; absent when the date is unknown.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delisted_date: Option<String>,
    /// Headline preview only: `context.ivRank1y` on a full dossier.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv_rank1y: Option<f64>,
    /// Headline preview only: `latest.atmIv` on a full dossier.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atm_iv: Option<f64>,
    /// Headline preview only: `latest.expectedMove1d` on a full dossier.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1d: Option<f64>,
    /// Headline preview only: `latest.pcVol` on a full dossier.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol: Option<f64>,
    /// Headline preview only: `context.pcVolPctl1y` on a full dossier.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol_pctl1y: Option<f64>,
    /// Headline preview only: `oiWalls.maxPain` on a full dossier.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pain: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.stocks().options_history()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetOptionsHistoryOptions {
    /// Trailing window. Omitted, the API applies its own default of `"1y"`, and any
    /// unrecognised value clamps to `"1y"` rather than erroring.
    ///
    /// `"5y"` means "everything stored", which is currently a little over two years, so
    /// `"5y"` and `"2y"` can answer with nearly the same series. Read the window actually
    /// served off `OptionsHistory.window` rather than assuming you got what you asked for:
    /// a FREE key always receives `"1y"` whatever it requests.
    ///
    /// Known values: `"1y"`, `"2y"`, `"5y"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
}

impl GetOptionsHistoryOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `window`.
    pub fn window(mut self, value: impl Into<String>) -> Self {
        self.window = Some(value.into());
        self
    }
}

/// The daily-aggregate time series for one stock or ETF, from
/// `client.stocks().options_history()`.
///
/// **Unlike `options_summary`, this never answers with a null payload.** A ticker
/// outside the covered universe, an unknown symbol, and a covered ticker with nothing
/// stored yet all return this object with an empty `series`, so read the array's length
/// rather than null-checking the payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsHistory {
    /// The API's `ticker` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Window the server actually served, which is not always the one you asked for: an
    /// unrecognised request clamps to `"1y"`, and so does any request on a FREE key.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// Ascending by date, oldest first. Same shape as the dossier's `latest` aggregate.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub series: Vec<OptionsAggregate>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.stocks().options_intraday_history()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetOptionsIntradayHistoryOptions {
    /// Trading session date, `"YYYY-MM-DD"` (Eastern). Omitted, the server serves the session
    /// the intraday board ran most recently: today's once the first cycle lands at 09:45 ET, the
    /// previous session before that. Read `OptionsIntradayHistory.session` for the date served.
    /// A malformed or future date is rejected with HTTP 400, code `invalid_session`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

impl GetOptionsIntradayHistoryOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `session`.
    pub fn session(mut self, value: impl Into<String>) -> Self {
        self.session = Some(value.into());
        self
    }
}

/// One ticker's numbers at one cycle of the intraday options board: counts, a ratio, a
/// percentile and a ticker-level implied volatility, as the board showed them at `asOf`. It
/// carries no contract symbol, strike, price, premium, open interest or print size. Readings
/// the server cannot compute are omitted, never zero-filled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsIntradayPoint {
    /// The board's cycle number within the session, starting at 1.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycle: Option<i64>,
    /// The cycle's snapshot time, Unix epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<i64>,
    /// The same moment as `"HH:mm ET"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of_et: Option<String>,
    /// Calls traded so far this session, across the chain.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_vol: Option<i64>,
    /// Puts traded so far this session.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put_vol: Option<i64>,
    /// `putVol / callVol`. Absent when `callVol` is 0.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol: Option<f64>,
    /// Contracts passing the unusual rule so far this session, up to 5: the same count as
    /// `intradayFlow.unusualCount` on the dossier.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unusual_count: Option<i64>,
    /// Percentile (0-100) of the ticker's largest qualifying unusual contract so far this
    /// session (same-day expiries excluded) against its own trailing year. Absent when nothing
    /// qualifies, and while that history holds fewer than 60 sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_premium_pctl1y: Option<f64>,
    /// At-the-money implied volatility as a fraction (`0.42` is 42%), read on the listed expiry
    /// closest to 30 calendar days out. Closely related to the end-of-day `atmIv`, but the two
    /// can differ on the same chain, so do not treat them as interchangeable. Absent when that
    /// expiry has no usable contract.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atm_iv: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One ticker's intraday options series for one session, from
/// `client.stocks().options_intraday_history()`, oldest cycle first.
///
/// The board is rebuilt every 15 minutes from 15-minute delayed chains, from 09:45 to 16:15 ET,
/// so a full session holds 27 cycles. A ticker appears only on the cycles where it was on the
/// board, so `series` can be shorter than `cycles` and the gaps show in each point's `cycle`
/// and `asOf`.
///
/// **No data is an empty `series`, not a null payload.** A weekend, a holiday, a session from
/// before the history was kept, a ticker outside the board and an unknown symbol all answer
/// with this object and nothing in `series`. The payload is `null` only on a FREE key's
/// `PRO_REQUIRED` preview.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsIntradayHistory {
    /// Canonical ticker.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The trading session served, ISO date (Eastern).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// `true` while that session's board is still updating (today, before the close); `false`
    /// for a completed or past session.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    /// How far the chain data behind each point trails the market, in minutes.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay_minutes: Option<i64>,
    /// Number of stored cycles in the session. `series` has fewer points when the ticker was not
    /// on the intraday board for some of them.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycles: Option<i64>,
    /// Cycles of the session with no stored history, ascending: a cycle that published no board,
    /// or one whose history was lost. This ticker's numbers at those cycles are unknown, not
    /// zero. Omitted when there are none.
    #[serde(default, deserialize_with = "crate::de::vec_i64")]
    pub missing_cycles: Vec<i64>,
    /// One point per cycle that carried this ticker, oldest first.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub series: Vec<OptionsIntradayPoint>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One ticker's row on the market-wide options radar, from `client.options().overview()`.
///
/// Every percentile here is against **that ticker's own trailing history**, never against
/// the rest of the board, so a row's `ivRank1y` says this name's implied volatility is high
/// for itself and says nothing about whether it is high next to another name's.
///
/// A covered ticker whose baseline is still building (roughly 60 sessions, plus a liquidity
/// floor) carries its raw readings with the percentiles and `interestScore` omitted, so
/// absent scores mean "not enough history yet", not "nothing interesting".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsOverviewRow {
    /// The API's `ticker` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Company name, or the fund name on an ETF row. Absent when unmapped.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Sector on a stock row. On an **ETF row this carries the fund's asset class**
    /// (`"Equity"`, `"Bond"`, `"Commodity"`, ...) rather than a sector, so do not feed the two
    /// boards' values into one sector breakdown.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sector: Option<String>,
    /// Session this row describes, ISO calendar day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Options-implied positioning lean, roughly -1 to 1, negative for put-heavy.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment: Option<f64>,
    /// Composite 0-100 blend of how extreme this row's readings are. Omitted while the baseline builds.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_score: Option<f64>,
    /// Put/call volume ratio for the session.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol: Option<f64>,
    /// Percentile (0-100) of `pcVol` within this ticker's own trailing year.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc_vol_pctl1y: Option<f64>,
    /// At-the-money implied volatility as a fraction, so `0.42` is 42%, read on the listed expiry
    /// closest to 30 calendar days out, with no interpolation to a constant 30-day maturity.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atm_iv: Option<f64>,
    /// Where `atmIv` sits in this ticker's own trailing-year range, 0-100.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv_rank1y: Option<f64>,
    /// `iv25p - iv25c`, on the same scale as the IVs: `0.03` is three IV points. Read on the same
    /// listed expiry as `atmIv`, the one closest to 30 calendar days out, with no interpolation.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skew25d: Option<f64>,
    /// Percentile (0-100) of `skew25d` within this ticker's own trailing year.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skew_pctl1y: Option<f64>,
    /// Estimated premium activity this session: volume times the closing mark times 100, summed
    /// in USD. A valuation at the mark, not observed spending; a session completed from a
    /// secondary feed is valued at each contract's last trade instead.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notional_vol: Option<f64>,
    /// Signed change of `atmIv` against its ~20-session mean. Rank "biggest IV moves" by absolute value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv_move20: Option<f64>,
    /// Calibrated 90% expected move over 1 trading session, as a fraction of price.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1d: Option<f64>,
    /// The same calibrated 90% range over 5 trading sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move5d: Option<f64>,
    /// The same calibrated 90% range over 20 trading sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move20d: Option<f64>,
    /// One-sigma expected move over 1 trading session: the industry convention, uncalibrated.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1s1d: Option<f64>,
    /// One-sigma expected move over 5 trading sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1s5d: Option<f64>,
    /// One-sigma expected move over 20 trading sessions.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_move1s20d: Option<f64>,
    /// Trailing-1y observation count, which is what drives the building-baseline state.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observations1y: Option<i64>,
    /// Unusually-active contracts this session.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unusual_count: Option<i64>,
    /// Largest volume/open-interest multiple among them. Absent when `unusualCount` is 0.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_vol_oi_ratio: Option<f64>,
    /// Largest premium among them, valued at the closing mark like `notionalVol` (at the last
    /// trade on a session completed from a secondary feed). Absent when `unusualCount` is 0.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_unusual_premium: Option<f64>,
    /// Side of the single heaviest open-interest wall, `"call"` or `"put"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wall_side: Option<String>,
    /// Strike of that wall.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wall_strike: Option<f64>,
    /// That wall's share of its own side's open interest, 0 to 1.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wall_share: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One ticker's highest-premium unusual contract in the completed session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsHighlight {
    /// The API's `ticker` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The API's `contract` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
    /// The API's `type` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The API's `strike` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike: Option<f64>,
    /// The API's `expiry` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<String>,
    /// The API's `dte` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dte: Option<i64>,
    /// The API's `volume` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// The API's `oi` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi: Option<i64>,
    /// The API's `volOiRatio` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vol_oi_ratio: Option<f64>,
    /// Volume times the closing mark times 100: an estimate at the mark, not money paid. On a
    /// session completed from a secondary feed it is valued at the contract's last trade instead.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium: Option<f64>,
    /// Percentile against this ticker's trailing-year largest daily unusual premiums, 0-100.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_pctl1y: Option<f64>,
    /// The API's `oiPrior` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_prior: Option<i64>,
    /// The API's `oiNext` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_next: Option<i64>,
    /// The API's `oiChange` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_change: Option<i64>,
    ///
    /// Known values: `"opened"`, `"closed"`, `"mixed"`, `"pending"`, `"unmatched"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_confirmation: Option<String>,
    /// Open-interest observation time in UTC epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_observed_at: Option<i64>,
    ///
    /// Known values: `"prior_settle"`, `"settled"`, `"next_session"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oi_vintage: Option<String>,
    /// Completed session, ISO calendar day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// UTC ISO timestamp when the build published this highlight.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    /// `completed` for an end-of-day session.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The market-wide options radar, from `client.options().overview()`.
///
/// **Two separately-ranked boards, never one.** `rows` is the covered stock universe and
/// `etfRows` is the covered ETF universe, each already sorted by `interestScore` descending
/// with unscored building-baseline rows last. Concatenating them produces a ranking that
/// means nothing, because every reading behind the score is a percentile of that ticker's
/// own past: an ETF's 90th percentile and a single stock's 90th percentile are measured
/// against different histories.
///
/// The aggregates split the same way. `medianIvRank`, `marketPcVol`, `extremeCount` and
/// `coverageCount` describe the stock board only; the four `etf`-prefixed fields describe
/// the ETF board and are omitted entirely when a build has no ETF rows.
///
/// End of day, not live: `asOf` is the latest completed session. The exception is
/// `intradayActiveCount`, `intradayRanking` and `capabilities`, which summarize today's
/// intraday board across stocks, are dated by `intradayAsOf` (epoch seconds) and
/// `intradayAsOfEt`, are the same on every tier, and are omitted before the day's first board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionsOverview {
    /// Session the build describes, ISO calendar day.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Median `ivRank1y` across the stock board.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub median_iv_rank: Option<f64>,
    /// Median put/call volume ratio across the stock board.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_pc_vol: Option<f64>,
    /// Stock rows reading as extreme today, out of `coverageCount`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extreme_count: Option<i64>,
    /// Full size of the stock board, which stays the full number even on a truncated FREE response.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage_count: Option<i64>,
    /// The stock board, ranked. FREE keys receive the top 25; the envelope's `totalCount` carries the full size.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub rows: Vec<OptionsOverviewRow>,
    /// The ETF board, ranked independently. FREE keys receive the top 25; `etfTotalCount` carries
    /// the full size. Omitted entirely when a build has no ETF rows.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub etf_rows: Vec<OptionsOverviewRow>,
    /// Stock session highlights, up to 3 for FREE keys and 10 for PRO. Omitted when empty.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub highlights: Vec<OptionsHighlight>,
    /// ETF session highlights, up to 3 for FREE keys and 10 for PRO. Omitted when empty.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub etf_highlights: Vec<OptionsHighlight>,
    /// Median `ivRank1y` across the ETF board.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_median_iv_rank: Option<f64>,
    /// Median put/call volume ratio across the ETF board.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_market_pc_vol: Option<f64>,
    /// ETF rows reading as extreme today, out of `etfCoverageCount`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_extreme_count: Option<i64>,
    /// Full size of the ETF board, which stays the full number even on a truncated FREE response.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_coverage_count: Option<i64>,
    /// Full ETF board size on a FREE response, mirroring what the envelope's `totalCount` does for stocks.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_total_count: Option<i64>,
    /// When this board was built, Unix epoch seconds (UTC). Pair it with `asOf`.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub built_at: Option<i64>,
    /// The rule the stock `highlights` were chosen by, `"ex0dte-v1"`. Absent when that list was
    /// built before the rule existed.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight_policy: Option<String>,
    /// The same for `etfHighlights`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etf_highlight_policy: Option<String>,
    /// Stocks on today's intraday board with at least one unusual contract so far. Stock board only.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intraday_active_count: Option<i64>,
    /// Up to 25 of those tickers, most unusual for their own history first.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub intraday_ranking: Vec<String>,
    /// Snapshot time of the intraday board `intradayActiveCount` and `intradayRanking` were read
    /// from, Unix epoch seconds. Omitted with them.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intraday_as_of: Option<i64>,
    /// The same moment as `"HH:mm ET"`. Omitted with them.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intraday_as_of_et: Option<String>,
    /// Where the intraday board lives and who can open it.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<OptionsCapabilities>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
