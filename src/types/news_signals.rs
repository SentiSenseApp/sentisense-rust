//! News signals: daily news event counts and headline score counts.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The window for the `client.news_signals()` methods: either `days`, or `from` and `to`
/// together. Leave all three unset (or pass `None`) for the API's default, the last 30 closed
/// days.
///
/// ```
/// use sentisense::types::NewsSignalsOptions;
///
/// let last_week = NewsSignalsOptions::new().days(7);
/// let november = NewsSignalsOptions::new().from("2026-11-01").to("2026-11-22");
/// # let _ = (last_week, november);
/// ```
///
/// The API answers `400 invalid_parameter` for `days` together with `from` or `to`, for `from`
/// or `to` alone, and for a window it cannot serve.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct NewsSignalsOptions {
    /// Closed days ending with yesterday (New York time), 1 to 90. Not combined with `from`
    /// and `to`. Omitted, the API uses 30.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// First day, `"YYYY-MM-DD"` (US Eastern): 2026-10-07 or later, and no later than
    /// yesterday. Give it with `to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Last day, `"YYYY-MM-DD"`, on or after `from`. A day later than yesterday is served as
    /// yesterday, and the window holds at most 366 days, both ends included. Give it with
    /// `from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl NewsSignalsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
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

/// One category of an event-counts response, in display order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EventCategory {
    /// Category key, as used in each day's `categories`, e.g. `"RESULTS"`.
    pub key: String,
    /// Display name, e.g. `"Results and outlook"`.
    pub name: String,
    /// The story event types this category groups, the same values as a story's event types.
    pub event_types: Vec<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One closed US Eastern day of an event-counts response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EventCountsDay {
    /// The day, `"YYYY-MM-DD"` (US Eastern).
    pub date: String,
    /// News headlines tagged to the entity that day; on the market route, every news headline
    /// of the day.
    #[serde(deserialize_with = "crate::de::i64")]
    pub headlines: i64,
    /// Headlines our events model placed in a category or in no event.
    #[serde(deserialize_with = "crate::de::i64")]
    pub classified: i64,
    /// Classified headlines that report no event.
    #[serde(deserialize_with = "crate::de::i64")]
    pub no_event: i64,
    /// `classified` minus `no_event`, which is also the sum of `categories`.
    #[serde(deserialize_with = "crate::de::i64")]
    pub with_event: i64,
    /// Headlines per category key, every key present, zero included. Read the keys in display
    /// order from [`EventCounts::categories`].
    #[serde(deserialize_with = "crate::de::map_i64")]
    pub categories: HashMap<String, i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Daily news event counts, the payload of `client.news_signals().event_counts()` and
/// `market_event_counts()`. Today is never served, and a day not counted yet is absent from
/// `days`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EventCounts {
    /// The entity as sent, or `"market"` on the market route.
    pub entity: String,
    /// First day of the window, `"YYYY-MM-DD"`: the one asked for, or on a free preview the
    /// first of the last 7 closed days.
    pub from: String,
    /// Last day of the window, `"YYYY-MM-DD"`: yesterday when a later day was asked for.
    pub to: String,
    /// Newest day in `days`, `"YYYY-MM-DD"`; `None` when no day is served.
    #[serde(default)]
    pub as_of: Option<String>,
    /// `"America/New_York"`, the calendar the days are counted in.
    pub timezone: String,
    /// The day coverage starts for this entity, `"YYYY-MM-DD"`, sent when the window begins
    /// before it: `days` then starts on it, and is empty if the whole window falls before it.
    /// `None` when the window starts on or after it.
    #[serde(default)]
    pub coverage_start: Option<String>,
    /// The categories, in display order.
    pub categories: Vec<EventCategory>,
    /// One entry per counted day, oldest first. Every counted day in the window is listed,
    /// zero counts included.
    pub days: Vec<EventCountsDay>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One level of a headline score, lowest first: headlines scored from `from` up to, but not
/// including, `to` on the 0 to 100 scale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HeadlineScoreLevel {
    /// Display name, e.g. `"Hedged forecast"`.
    pub name: String,
    /// Lowest score in the level, inclusive.
    pub from: f64,
    /// Score where the next level starts, exclusive; `None` for the top level.
    #[serde(default)]
    pub to: Option<f64>,
    /// Whether the level counts toward the day's `strong`.
    pub strong: bool,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One score definition of a headline-scores response. A headline is strong on the score when
/// it scores `strong_from` or more; one scored below the lowest level counts in `rated` only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HeadlineScore {
    /// Score key, as used in each day's `scores`: `"UNCERTAINTY"`, `"PROMOTION"` or
    /// `"RESOLUTION"`.
    pub key: String,
    /// Display name, e.g. `"Expressed uncertainty"`.
    pub name: String,
    /// The score, on the 0 to 100 scale, from which a headline counts as strong.
    pub strong_from: f64,
    /// What strong means for this score, in words.
    pub strong_label: String,
    /// The score's levels, lowest first.
    pub levels: Vec<HeadlineScoreLevel>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One score on one day of a headline-scores response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HeadlineScoreCounts {
    /// Headlines that received this score, at most the day's `rated`.
    #[serde(deserialize_with = "crate::de::i64")]
    pub rated: i64,
    /// Headlines that scored `strongFrom` or more, the sum of the strong levels.
    #[serde(deserialize_with = "crate::de::i64")]
    pub strong: i64,
    /// Headlines per level, in the order of the score's `levels`.
    #[serde(deserialize_with = "crate::de::vec_i64")]
    pub levels: Vec<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One closed US Eastern day of a headline-scores response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HeadlineScoresDay {
    /// The day, `"YYYY-MM-DD"` (US Eastern).
    pub date: String,
    /// News headlines tagged to the entity that day; on the market route, every news headline
    /// of the day.
    #[serde(deserialize_with = "crate::de::i64")]
    pub headlines: i64,
    /// Headlines our decision models scored, at most `headlines`.
    #[serde(deserialize_with = "crate::de::i64")]
    pub rated: i64,
    /// Headlines strong on at least one score, each counted once, so it can be less than the
    /// sum of the scores' `strong`.
    #[serde(deserialize_with = "crate::de::i64")]
    pub strong_headlines: i64,
    /// Per score key, that day's counts. Read the keys in display order from
    /// [`HeadlineScores::scores`].
    pub scores: HashMap<String, HeadlineScoreCounts>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Daily headline score counts, the payload of `client.news_signals().headline_scores()` and
/// `market_headline_scores()`. These are counts per day, not the SentiSense Score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HeadlineScores {
    /// The entity as sent, or `"market"` on the market route.
    pub entity: String,
    /// First day of the window, `"YYYY-MM-DD"`: the one asked for, or on a free preview the
    /// first of the last 7 closed days.
    pub from: String,
    /// Last day of the window, `"YYYY-MM-DD"`: yesterday when a later day was asked for.
    pub to: String,
    /// Newest day in `days`, `"YYYY-MM-DD"`; `None` when no day is served.
    #[serde(default)]
    pub as_of: Option<String>,
    /// `"America/New_York"`, the calendar the days are counted in.
    pub timezone: String,
    /// The day coverage starts for this entity, `"YYYY-MM-DD"`, sent when the window begins
    /// before it: `days` then starts on it, and is empty if the whole window falls before it.
    /// `None` when the window starts on or after it.
    #[serde(default)]
    pub coverage_start: Option<String>,
    /// The score definitions, in display order.
    pub scores: Vec<HeadlineScore>,
    /// One entry per counted day, oldest first.
    pub days: Vec<HeadlineScoresDay>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
