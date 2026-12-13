//! Documents and AI-curated news stories.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// Per-entity sentiment classification with resolved entity details.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SentimentEntry {
    /// The API's `ticker` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The API's `name` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The API's `entityId` value.
    pub entity_id: String,
    /// The API's `entityType` value.
    pub entity_type: String,
    /// The API's `sentiment` value.
    pub sentiment: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Document object with sentiment metrics and metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Document {
    /// The API's `id` value.
    pub id: String,
    /// The API's `url` value.
    pub url: String,
    ///
    /// Known values: `"NEWS"`, `"REDDIT"`, `"X"`, `"SUBSTACK"`, `"YOUTUBE"`.
    pub source: String,
    /// Publisher name for a news article, e.g. `"The Motley Fool"`. Null on social sources,
    /// where the publisher is the platform already named in `source`, so fall back to
    /// `source` for a label rather than printing an empty string.
    ///
    /// The API sends the key on every document row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    /// When the document was published, in epoch seconds.
    #[serde(deserialize_with = "crate::de::i64")]
    pub published: i64,
    /// Overall sentiment score, -1.0 to 1.0. `None` when the document has no score yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_sentiment: Option<f64>,
    /// Publisher reliability score. `None` when the publisher has no score.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reliability: Option<f64>,
    /// The API's `sentiment` value.
    pub sentiment: Vec<SentimentEntry>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// What the document-metrics endpoints return: `documents().by_ticker()`,
/// `by_ticker_range()`, `by_entity()`, `search()` and `by_source()` all resolve to
/// this. The rows are in `documents`, and this is NOT the `PreviewResponse`
/// envelope: there is no `isPreview` or `data`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct DocumentSearchResponse {
    /// The API's `documents` value.
    pub documents: Vec<Document>,
    /// Total matching documents before any limit was applied.
    #[serde(deserialize_with = "crate::de::i64")]
    pub total_count: i64,
    /// Ticker the query resolved to, or `null` when the query was not ticker-scoped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_ticker: Option<String>,
    /// Source filter applied, or `"ALL"` when unfiltered.
    pub source: String,
    /// The API's `startDate` value.
    pub start_date: String,
    /// The API's `endDate` value.
    pub end_date: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Story cluster with title, sentiment, and metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StoryCluster {
    /// The API's `id` value.
    pub id: String,
    /// The API's `title` value.
    pub title: String,
    /// The API's `clusterSize` value.
    #[serde(deserialize_with = "crate::de::i64")]
    pub cluster_size: i64,
    /// The API's `averageSentiment` value.
    pub average_sentiment: f64,
    /// Unix timestamp in seconds when the cluster was assembled by our pipeline.
    #[serde(deserialize_with = "crate::de::i64")]
    pub clustered_at: i64,
    /// How the story was authored: `"ORIGINAL"` for an editorially authored SentiSense
    /// Original, `"AI"` for a pipeline-generated story. Optional because an older API
    /// build omits it, in which case it is `None` rather than `"AI"`.
    ///
    /// Known values: `"ORIGINAL"`, `"AI"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story_source: Option<String>,
    /// True while the story is still being revised as the event develops. Optional
    /// because an older API build omits it, in which case it is `None` rather than
    /// `false`: read that as "not known", not as "settled".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_live: Option<bool>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One dated update on a live story, in [`StoryDetail::timeline`] (newest first, empty when a
/// story has none).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StoryTimelineEntry {
    /// Publication time of this update, Unix milliseconds.
    #[serde(deserialize_with = "crate::de::i64")]
    pub published_at: i64,
    /// `"INITIAL"`, `"UPDATE"` or `"CORRECTION"`. Left open: an unrecognised label is
    /// served through rather than rejected, so branch on the three known values and let
    /// anything else fall through to a neutral rendering.
    ///
    /// Known values include `"INITIAL"`, `"UPDATE"`, `"CORRECTION"`.
    pub update_type: String,
    /// The update text, markdown.
    pub content: String,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Returned by `client.documents().search_stories()`, `client.documents().stories()`, `client.documents().stories_by_ticker()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Story {
    /// The API's `cluster` value.
    pub cluster: StoryCluster,
    /// Human-formatted labels for display, e.g. `"Apple Inc (AAPL)"`. For display only; do not parse symbols out of these. Use `tickers` programmatically.
    pub display_tickers: Vec<String>,
    /// Bare ticker symbols for programmatic use, e.g. `"AAPL"`. Use these to filter or look up stocks.
    pub tickers: Vec<String>,
    /// The API's `primaryEntityNames` value.
    pub primary_entity_names: Vec<String>,
    /// The API's `impactScore` value.
    pub impact_score: f64,
    /// Unix timestamp in seconds when the story first broke. Null when the story has no representative document timestamp yet.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub broke_at: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.documents().by_ticker()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetByTickerOptions {
    ///
    /// Known values: `"news"`, `"reddit"`, `"x"`, `"substack"`, `"youtube"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The API's `days` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// The API's `hours` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<i64>,
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetByTickerOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `source`.
    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }

    /// Sets `hours`.
    pub fn hours(mut self, value: impl Into<i64>) -> Self {
        self.hours = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.documents().by_ticker_range()`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetByTickerRangeOptions {
    /// The API's `startDate` value.
    pub start_date: String,
    /// The API's `endDate` value.
    pub end_date: String,
    ///
    /// Known values: `"news"`, `"reddit"`, `"x"`, `"substack"`, `"youtube"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetByTickerRangeOptions {
    /// A value with the required `startDate`, `endDate` set and every optional field unset.
    pub fn new(start_date: impl Into<String>, end_date: impl Into<String>) -> Self {
        Self {
            start_date: start_date.into(),
            end_date: end_date.into(),
            source: None,
            limit: None,
        }
    }

    /// Sets `source`.
    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.documents().by_entity()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetByEntityOptions {
    ///
    /// Known values: `"news"`, `"reddit"`, `"x"`, `"substack"`, `"youtube"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The API's `days` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// The API's `hours` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<i64>,
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetByEntityOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `source`.
    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }

    /// Sets `hours`.
    pub fn hours(mut self, value: impl Into<i64>) -> Self {
        self.hours = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.documents().search()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SearchDocumentsOptions {
    ///
    /// Known values: `"news"`, `"reddit"`, `"x"`, `"substack"`, `"youtube"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The API's `days` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl SearchDocumentsOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `source`.
    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.documents().by_source()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetBySourceOptions {
    /// The API's `days` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// The API's `hours` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<i64>,
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Result ordering. `latest` (default) returns newest first. `top` returns a
    /// reliability-first ranking that surfaces recent content from high-authority
    /// publishers ahead of low-authority floods.
    ///
    /// Known values: `"latest"`, `"top"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}

impl GetBySourceOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }

    /// Sets `hours`.
    pub fn hours(mut self, value: impl Into<i64>) -> Self {
        self.hours = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `sort`.
    pub fn sort(mut self, value: impl Into<String>) -> Self {
        self.sort = Some(value.into());
        self
    }
}

/// Options for `client.documents().stories()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetStoriesOptions {
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Accepted by the endpoint but ignored, so it does not narrow the window. Use
    /// `filterHours` for the look-back, and pass `days * 24` if you are thinking in days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// The API's `offset` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Look-back window in hours, for example 48 for the last two days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_hours: Option<i64>,
}

impl GetStoriesOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }

    /// Sets `offset`.
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// Sets `filterHours`.
    pub fn filter_hours(mut self, value: impl Into<i64>) -> Self {
        self.filter_hours = Some(value.into());
        self
    }
}

/// Options for `client.documents().search_stories()`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SearchStoriesOptions {
    /// Free text, for example `fed decision` or `kb/company/1 guidance`. Explicit entity ids are
    /// read first, then entities recognised in the text, then the remaining words as keywords that
    /// must all appear in the story's own title or summary. A blank query is rejected with a 400.
    pub query: String,
    /// Look-back window in days, 1 to 30, defaulting to 7. Stories older than 30 days are archived and not searchable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// Maximum number of stories, defaulting to 20 and capped at 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl SearchStoriesOptions {
    /// A value with the required `query` set and every optional field unset.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            days: None,
            limit: None,
        }
    }

    /// Sets `days`.
    pub fn days(mut self, value: impl Into<i64>) -> Self {
        self.days = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}

/// Options for `client.documents().stories_by_ticker()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GetStoriesByTickerOptions {
    /// The API's `limit` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetStoriesByTickerOptions {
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

/// One side of a story aspect's perspective. An empty side has empty text and `confidence` 0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StoryPerspectiveView {
    /// The opening line, markdown.
    pub hook: String,
    /// The risks or catalysts behind this side.
    pub risks_or_catalysts: Vec<String>,
    /// The closing line, markdown.
    pub conclusion: String,
    /// Model confidence in this side.
    pub confidence: f64,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One aspect of a story with its bull and bear views, in [`StoryDetail::aspect_perspectives`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StoryAspectPerspective {
    /// The aspect's name.
    pub aspect_name: String,
    /// The aspect's type, such as `"PRIMARY"`.
    pub aspect_type: String,
    /// The bull view.
    pub bullish_view: StoryPerspectiveView,
    /// The bear view.
    pub bearish_view: StoryPerspectiveView,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One event class a story's classified headlines report, in [`StoryDetail::event_types`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StoryEventTypeShare {
    /// The event class.
    ///
    /// Known values include `"EARNINGS"`, `"GUIDANCE"`, `"MA"`, `"DEAL"`, `"PRODUCT"`,
    /// `"LEGAL_REG"`, `"MGMT"`.
    #[serde(rename = "type")]
    pub event_type: String,
    /// Fraction of the story's classified headlines in this class.
    pub share: f64,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An entity related to a story, in [`StoryDetail::related_entities`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StoryRelatedEntity {
    /// The entity's id.
    pub entity_id: String,
    /// Display name.
    pub name: String,
    /// `None` for an entity with no ticker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// The entity type, such as `"COMPANY"` or `"PERSON"`.
    #[serde(rename = "type")]
    pub entity_type: String,
    /// True for the story's main subjects.
    pub is_primary: bool,
    /// `None` when the story holds no count for the entity.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub frequency: Option<i64>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The full detail of one story, from `client.documents().story_detail()`: a flat object, not
/// a preview envelope.
///
/// The text fields are AI-written markdown. `narrative_body` cites its sources as `[docN]`,
/// which `citation_links` maps to article URLs. `bullish_view` and `bearish_view` are `""`
/// when the sources hold no case on that side, never null.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StoryDetail {
    /// The story (cluster) id.
    pub id: String,
    /// When the cluster was created, Unix milliseconds.
    #[serde(deserialize_with = "crate::de::i64")]
    pub created_at: i64,
    /// Last content update, Unix milliseconds.
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_updated_at: Option<i64>,
    /// AI-generated story title.
    pub title: String,
    /// AI-written summary, markdown.
    pub summarized_content: String,
    /// Full AI-written narrative, markdown with `[docN]` citation references.
    pub narrative_body: String,
    /// AI-written bull perspective, markdown; `""` when the sources hold no bullish case.
    pub bullish_view: String,
    /// AI-written bear perspective, markdown; `""` when the sources hold no bearish case.
    pub bearish_view: String,
    /// Per-aspect bull and bear views. Empty when there are none.
    pub aspect_perspectives: Vec<StoryAspectPerspective>,
    /// Maps each `docN` reference in `narrative_body` to an article URL.
    pub citation_links: std::collections::HashMap<String, String>,
    /// Aggregate sentiment, -1.0 to 1.0.
    pub average_sentiment: f64,
    /// Story momentum score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub momentum_score: Option<f64>,
    /// Model confidence in the story content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_confidence: Option<f64>,
    /// Number of source articles.
    #[serde(deserialize_with = "crate::de::i64")]
    pub cluster_size: i64,
    /// Source types of the story's documents, most documents first.
    pub sources_list: Vec<String>,
    /// Primary story category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_category: Option<String>,
    /// The event the story is mostly about: the class with the largest share of its classified
    /// headlines. Absent when no classified headline reports an event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_event_type: Option<String>,
    /// Each event class the classified headlines report, largest share first. Empty when
    /// headlines were classified and none reports an event; absent when none was classified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_types: Option<Vec<StoryEventTypeShare>>,
    /// Publisher names.
    pub publishers_list: Vec<String>,
    /// `None` when the story's publishers carry no reliability scores.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_publisher: Option<String>,
    /// The leading publisher names.
    pub top_publishers: Vec<String>,
    /// Bare ticker symbols.
    pub tickers: Vec<String>,
    /// Labels for display only; read symbols from `tickers`.
    pub display_tickers: Vec<String>,
    /// Every entity name on the story.
    pub primary_entity_names: Vec<String>,
    /// All of the story's entities.
    pub related_entities: Vec<StoryRelatedEntity>,
    /// Whether the story is archived.
    pub archived: bool,
    /// Total documents in the cluster.
    #[serde(deserialize_with = "crate::de::i64")]
    pub total_documents: i64,
    /// `"ORIGINAL"` for an editorially authored SentiSense Original, `"AI"` for a pipeline
    /// story.
    pub story_source: String,
    /// True while the story is a developing one that we are actively updating.
    pub is_live: bool,
    /// Dated updates, newest first; empty when the story has none.
    pub timeline: Vec<StoryTimelineEntry>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
