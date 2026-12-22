//! Market Mood, sentiment rollups and the AI market summary.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Options for `client.market_mood().get()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketMoodOptions {
    /// Days of history to return. Omit to get the API's default of 180.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
}

impl MarketMoodOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }
}

/// A stock named on a `SentimentSectorRow`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentStockRef {
    /// Member stock ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// That stock's sentiment polarity, from -1 (bearish) to 1 (bullish).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One stock's SentiSense Score shift inside its own sector, from a [`SentimentSectorRow`]'s
/// `score_shifts`. `score_change7d` compares two averages that end on the same day, the 7-day
/// average Score minus the 30-day average Score; it is not the change since a week ago.
///
/// The API omits a field rather than sending `null`, so every field is optional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentSectorScoreShift {
    /// Stock ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Company name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// `"improving"` for a rising Score, `"deteriorating"` for a falling one.
    ///
    /// Known values include `"improving"`, `"deteriorating"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// The stock's 30-day average SentiSense Score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score30d: Option<f64>,
    /// Band label for `score30d`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score30d_label: Option<String>,
    /// The stock's 7-day average SentiSense Score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score7d: Option<f64>,
    /// Band label for `score7d`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score7d_label: Option<String>,
    /// `score7d` minus `score30d`, in Score points, computed before rounding. The two averages
    /// and the difference are rounded independently, so the printed fields can differ by 0.0001.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_change7d: Option<f64>,
    /// Mentions of the stock over the last 7 days.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions7d: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One of a sector's most mentioned stocks, from a [`SentimentSectorRow`]'s `most_mentioned`.
/// A mention count measures attention only and says nothing about direction.
///
/// The API omits a field rather than sending `null`, so every field is optional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentSectorMostMentioned {
    /// Stock ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Company name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Mentions of the stock over the last 7 days.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions7d: Option<i64>,
    /// `mentions7d` as a share of the sector's `totalMentions`, from 0 to 1, rounded down to 4
    /// decimals so a sector's shares never add up past 1.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_share: Option<f64>,
    /// The stock's 7-day average SentiSense Score. Omitted when the stock has none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score7d: Option<f64>,
    /// Band label for `score7d`. Omitted with it.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score7d_label: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One GICS sector on `market_mood().sentiment_sectors()`, read against the market's own
/// news-and-social tone. Compare sectors on `consensusVsMarket`: financial news reads positive as
/// a genre, so `meanSentiment` is bullish for most sectors on most days.
///
/// The API omits a field rather than sending `null`, so every field is optional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentSectorRow {
    /// GICS level-1 sector name, e.g. `"Information Technology"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sector: Option<String>,
    /// Mean sentiment polarity across the sector's covered stocks, from -1 to 1.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean_sentiment: Option<f64>,
    /// Tone label for `meanSentiment`.
    ///
    /// Known values include `"Bullish"`, `"Neutral"`, `"Bearish"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Mean SentiSense Score across the sector's covered stocks: signed, conviction-weighted, with no fixed range.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean_score: Option<f64>,
    /// Band label for `meanScore`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_label: Option<String>,
    /// The sector's directional-consensus ratio over its stocks' summed bullish and bearish
    /// mentions, between -1 and 1. A tone ratio on its own scale, not a SentiSense Score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consensus_ratio: Option<f64>,
    /// `consensusRatio` minus the snapshot's `marketConsensusRatio`. Positive means the sector runs
    /// hotter than the market over the same window; negative means cooler than the market, which
    /// is not the same as bearish.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consensus_vs_market: Option<f64>,
    /// Band label for `consensusVsMarket`.
    ///
    /// Known values include `"Hotter than market"`, `"In line with market"`, `"Cooler than market"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consensus_label: Option<String>,
    /// Summed bullish mentions of the sector's stocks over the window.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bull_mentions: Option<i64>,
    /// Summed bearish mentions of the sector's stocks over the window.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bear_mentions: Option<i64>,
    /// Member stocks that had a sentiment reading.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_count: Option<i64>,
    /// Summed mention volume across those stocks.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_mentions: Option<i64>,
    /// The sector's most bullish member stock.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_stock: Option<SentimentStockRef>,
    /// The sector's most bearish member stock.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom_stock: Option<SentimentStockRef>,
    /// The sector's own largest SentiSense Score shifts: up to 5 `"improving"` stocks, largest
    /// first, then up to 5 `"deteriorating"`, most negative first. Only stocks that clear the
    /// movers board's mention floor and carry both averaged Scores appear. An empty list means
    /// no stock in the sector qualified that day; `None` on a snapshot written before this
    /// field existed.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub score_shifts: Vec<SentimentSectorScoreShift>,
    /// Up to 5 of the sector's most mentioned stocks over the last 7 days, most mentioned
    /// first. An empty list means no covered stock had a mention; `None` on a snapshot written
    /// before this field existed.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub most_mentioned: Vec<SentimentSectorMostMentioned>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The per-sector sentiment rollup returned by `market_mood().sentiment_sectors()`, a daily
/// precomputed snapshot. Before the first snapshot is built, `sectors` is empty and the other
/// fields are absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentSectors {
    /// Snapshot schema version, e.g. `"1.0"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<String>,
    /// When the rollup was computed, epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<i64>,
    /// New York calendar day the snapshot represents, ISO `YYYY-MM-DD`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// One-line summary: the most and least bullish sector, and the covered stock count.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub narrative: Option<String>,
    /// The whole covered universe's directional-consensus ratio for the window, between -1 and 1:
    /// the market reading each row's `consensusVsMarket` is measured against.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_consensus_ratio: Option<f64>,
    /// One row per GICS sector.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub sectors: Vec<SentimentSectorRow>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One day of sentiment breadth: how the covered stocks split between bullish, neutral and
/// bearish, each stock casting one vote by its mean sentiment.
///
/// The `*Pct` fields count stocks; the `*MentionPct` fields weight the same votes by each stock's
/// mention volume. When the two disagree, a few heavily covered names are carrying the tone.
/// Shares are percentages from 0 to 100 (`51.5` means 51.5%). The API omits a field rather than
/// sending `null`, so every field is optional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentBreadthBucket {
    /// New York calendar day of this bucket, ISO `YYYY-MM-DD`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Stocks with a reading that cleared the snapshot's `minMentions`: the breadth denominator.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub covered_stocks: Option<i64>,
    /// Summed mention volume across those stocks.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_mentions: Option<i64>,
    /// Covered stocks classified bullish.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bullish: Option<i64>,
    /// Covered stocks classified neutral.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neutral: Option<i64>,
    /// Covered stocks classified bearish.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bearish: Option<i64>,
    /// Bullish share of covered stocks, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bullish_pct: Option<f64>,
    /// Neutral share of covered stocks, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neutral_pct: Option<f64>,
    /// Bearish share of covered stocks, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bearish_pct: Option<f64>,
    /// `bullishPct` minus `bearishPct`, in percentage points, from -100 to 100.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_breadth: Option<f64>,
    /// Bullish share of mentions rather than of stocks, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bullish_mention_pct: Option<f64>,
    /// Neutral share of mentions, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neutral_mention_pct: Option<f64>,
    /// Bearish share of mentions, in percent.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bearish_mention_pct: Option<f64>,
    /// Population standard deviation of the covered stocks' sentiment polarity (each from -1 to 1):
    /// high when stocks disagree with each other, low when they share one mood. Absent when fewer
    /// than two stocks are covered.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment_dispersion: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Market-wide sentiment breadth returned by `market_mood().sentiment_breadth()`, a daily
/// precomputed snapshot. Before the first snapshot is built, `series` is empty and the other
/// fields are absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentBreadth {
    /// Snapshot schema version, e.g. `"1.0"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<String>,
    /// When the rollup was computed, epoch seconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<i64>,
    /// New York calendar day the snapshot represents, ISO `YYYY-MM-DD`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Minimum mention volume for a stock to count toward breadth.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mentions: Option<i64>,
    /// The newest entry of `series`, also served on its own here.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest: Option<SentimentBreadthBucket>,
    /// Daily buckets, oldest to newest.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub series: Vec<SentimentBreadthBucket>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// AI-generated market summary with headline and analysis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketSummary {
    /// Not populated by the API (always empty); retained for backward compatibility.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_mentions: Option<i64>,
    /// Not populated by the API (always empty); retained for backward compatibility.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub top_active_stocks: Vec<String>,
    /// Timestamp when this data was last updated (epoch milliseconds).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<i64>,
    /// 1-2 sentence headline/punchline (may be null if unavailable).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// Full markdown analysis content (may be null if unavailable).
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded_content: Option<String>,
    /// Timestamp when the AI summary was generated (epoch seconds, may be null).
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The Market Mood reading, for the market and by sector.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketMood {
    /// The market-wide reading.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<MarketMoodMarket>,
    /// Each sector's reading, by sector name.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub sectors: std::collections::HashMap<String, MarketMoodSectorSummary>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The market-wide Market Mood, in `MarketMood`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketMoodMarket {
    /// Latest score, 0 (fear) to 100 (greed). `null` when there is no data.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_score: Option<f64>,
    /// The band the score falls in, from `"Extreme Fear"` to `"Extreme Greed"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    /// Change against about seven days ago. `null` when there is not enough history.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekly_change: Option<f64>,
    /// The signals behind the latest reading, up to six. Match on `key`, not on position.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub signals: Vec<MarketMoodSignal>,
    /// Daily readings, oldest first.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub history: Vec<MarketMoodHistoryPoint>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One signal behind the Market Mood.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketMoodSignal {
    /// `"social_sentiment"`, `"market_direction"`, `"fear_gauge"`, `"social_momentum"`,
    /// `"spy_trend"` or `"options_flow"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Display label.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Latest value, 0 to 100.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Change against about seven days ago. `null` when there is not enough history.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One day of Market Mood history. A signal is `null` on a day it had no reading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketMoodHistoryPoint {
    /// New York calendar day, `"YYYY-MM-DD"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Epoch milliseconds.
    #[serde(default, deserialize_with = "crate::de::opt_i64")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// That day's score.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// Social sentiment.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_sentiment: Option<f64>,
    /// Market direction.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_direction: Option<f64>,
    /// Risk appetite, read from the VIX and inverted.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fear_gauge: Option<f64>,
    /// Social momentum.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_momentum: Option<f64>,
    /// S&P 500 trend.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spy_trend: Option<f64>,
    /// Options flow.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_flow: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One sector's Market Mood.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketMoodSectorSummary {
    /// Latest score, 0 to 100.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_score: Option<f64>,
    /// The band the score falls in.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    /// Change against about seven days ago. `null` when there is not enough history.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekly_change: Option<f64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
