//! Congressional STOCK Act trading disclosures.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Asset-type-specific detail on a congressional trade.
///
/// `null` for plain `Stock`/`ETF` holdings. When present it is a discriminated
/// ("oneOf") shape keyed by `kind`. Today only options carry metadata; new asset
/// types slot in additively under their own `kind`. Only the fields relevant to
/// `kind` are present.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AssetMetadata {
    /// Discriminator; currently only `"OPTION"`.
    ///
    /// Known values: `"OPTION"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// `"CALL"` or `"PUT"` (OPTION).
    ///
    /// Known values: `"CALL"`, `"PUT"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_type: Option<String>,
    /// Strike in dollars (OPTION).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike_price: Option<f64>,
    /// Expiry as ISO `"YYYY-MM-DD"` (OPTION).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A congressional STOCK Act trade disclosure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CongressTrade {
    /// The API's `politicianName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub politician_name: Option<String>,
    /// The API's `firstName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// The API's `lastName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    ///
    /// Known values: `"SENATE"`, `"HOUSE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chamber: Option<String>,
    /// Party affiliation, or `null` when the disclosure carries none. Nulls are uncommon but
    /// real on the ticker-scoped feed, so build a label from what is present rather than
    /// interpolating this directly.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party: Option<String>,
    /// Two-letter state, or `null` when the disclosure carries none. Same caveat as `party`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The API's `bioguideId` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bioguide_id: Option<String>,
    /// The API's `imageUrl` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// The API's `ticker` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub ticker: String,
    /// The API's `assetDescription` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_description: Option<String>,
    ///
    /// Known values: `"Stock"`, `"ETF"`, `"Stock Option"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_type: Option<String>,
    /// Structured asset detail, or `null`/absent for plain stocks and ETFs.
    /// For options carries optionType/strikePrice/expirationDate under `kind: "OPTION"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_metadata: Option<AssetMetadata>,
    ///
    /// Known values: `"PURCHASE"`, `"SALE"`, `"EXCHANGE"`, `"OTHER"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<String>,
    /// The API's `transactionDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_date: Option<String>,
    /// The API's `disclosureDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disclosure_date: Option<String>,
    /// The API's `disclosureDelayDays` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disclosure_delay_days: Option<i64>,
    /// Raw STOCK Act range (e.g., "$1,001 - $15,000").
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_range: Option<String>,
    /// Lower bound of `amount_range` in dollars: `0` on the "$0 - $1,000" bracket, `None` only
    /// when the filing states no lower bound.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_min: Option<i64>,
    /// Upper bound of `amount_range` in dollars. `None` on an open-ended range such as
    /// "Over $50,000,000", so read `amount_range` for the label.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_max: Option<i64>,
    ///
    /// Known values: `"Self"`, `"Spouse"`, `"Child"`, `"Joint"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The API's `urlSlug` value.
    #[serde(
        default = "crate::de::missing_identity",
        deserialize_with = "crate::de::identity"
    )]
    pub url_slug: String,
    /// The API's `sentiSenseScore` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senti_sense_score: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Summary statistics for a tracked politician.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PoliticianSummary {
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
    /// The API's `firstName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// The API's `lastName` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    ///
    /// Known values: `"SENATE"`, `"HOUSE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chamber: Option<String>,
    /// The API's `party` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party: Option<String>,
    /// The API's `state` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The API's `bioguideId` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bioguide_id: Option<String>,
    /// The API's `imageUrl` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// The API's `kbEntityId` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_entity_id: Option<String>,
    /// The API's `totalTrades` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_trades: Option<i64>,
    /// The API's `purchaseCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_count: Option<i64>,
    /// The API's `saleCount` value.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_count: Option<i64>,
    /// The API's `latestTradeDate` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_trade_date: Option<String>,
    /// The API's `sentiSenseScore` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senti_sense_score: Option<f64>,
    /// True for a member who has left Congress. The members roster serves only sitting
    /// members, so this reads true only on a member detail or directory response. Render
    /// the tense accordingly ("Former Senator").
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub former: Option<bool>,
    /// Year the member left Congress, e.g. `"2021"`. Null for a sitting member.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub served_until: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One entry in the member discovery directory: identity and page slug, no trade data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PoliticianDirectoryEntry {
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
    ///
    /// Known values: `"SENATE"`, `"HOUSE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chamber: Option<String>,
    /// The API's `party` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party: Option<String>,
    /// The API's `state` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The API's `bioguideId` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bioguide_id: Option<String>,
    /// The API's `imageUrl` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// True for a member who has left Congress.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub former: Option<bool>,
    /// Year the member left Congress, e.g. `"2021"`. Null for a sitting member.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub served_until: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The `data` payload of the member discovery directory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PoliticianDirectory {
    /// Total members matching the filter, before pagination.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// The API's `members` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub members: Vec<PoliticianDirectoryEntry>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Wire envelope for the directory (always full, never a preview).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PoliticianDirectoryResponse {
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
    pub data: Option<PoliticianDirectory>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.politicians().directory()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetPoliticianDirectoryOptions {
    /// Case-insensitive filter across display name, state and slug.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// Page size (default 50, max 200).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Pagination offset (default 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl GetPoliticianDirectoryOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `q`.
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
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
}

/// Detailed politician profile with recent trades and top tickers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PoliticianDetail {
    /// The API's `profile` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<PoliticianSummary>,
    /// The API's `recentTrades` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub recent_trades: Vec<CongressTrade>,
    /// The API's `topTickers` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub top_tickers: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.politicians().filings()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetPoliticiansOptions {
    /// Number of days to look back (1-365). Defaults to 90.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
}

impl GetPoliticiansOptions {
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

/// Options for `client.politicians().activity()`, which pages on top of the shared lookback window.
///
/// The market-wide feed is far longer than one response: a 90-day window is routinely well
/// over a thousand disclosures and the server returns 200 of them by default. Read
/// `totalCount` on the envelope to size the walk, then step through with `limit` and
/// `offset`. Omitting both keeps the original single 200-row request.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetPoliticianActivityOptions {
    /// Number of days to look back (1-365). Defaults to 90.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_days: Option<i64>,
    /// Rows to return. Must be >= 1; the server rejects 0 or negative with HTTP 400
    /// (`invalid_limit`) and caps anything above 500 at 500. Omit for the default 200.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Row offset to start from. Defaults to 0, and unlike the holders endpoint it works
    /// without `limit`. An offset past the end returns an empty `data` array, not an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl GetPoliticianActivityOptions {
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

    /// Sets `offset`.
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }
}

/// Paging over one member's trade history on `member`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetPoliticianMemberOptions {
    /// Trades to return. Must be >= 1; the server rejects 0 or negative with HTTP 400
    /// (`invalid_limit`) and caps anything above 500 at 500. Omit for the default 200,
    /// which covers a member's entire history for all but a dozen of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Trade offset to start from. Defaults to 0. An offset past the end returns an
    /// empty `recentTrades` array, not an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl GetPoliticianMemberOptions {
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
}
