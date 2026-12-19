//! `client.documents()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.documents()`. API docs: <https://sentisense.ai/docs/api/documents/>
#[derive(Debug, Clone, Copy)]
pub struct Documents<'a> {
    client: &'a Client,
}

impl<'a> Documents<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get document metrics for a stock. The rows are in `documents`.
    ///
    /// `GET /api/v1/documents/ticker/{ticker}`
    pub async fn by_ticker(
        self,
        ticker: &str,
        options: impl Into<Option<GetByTickerOptions>>,
    ) -> Result<DocumentSearchResponse> {
        let options: Option<GetByTickerOptions> = options.into();
        let path = path("/api/v1/documents/ticker/{}", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get document metrics for a stock within a date range. The rows are in `documents`.
    ///
    /// `GET /api/v1/documents/ticker/{ticker}/range`
    pub async fn by_ticker_range(
        self,
        ticker: &str,
        options: &GetByTickerRangeOptions,
    ) -> Result<DocumentSearchResponse> {
        let path = path("/api/v1/documents/ticker/{}/range", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(Some(options))?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get document metrics for an entity. The rows are in `documents`.
    ///
    /// `GET /api/v1/documents/entity/{entityId}`
    pub async fn by_entity(
        self,
        entity_id: &str,
        options: impl Into<Option<GetByEntityOptions>>,
    ) -> Result<DocumentSearchResponse> {
        let options: Option<GetByEntityOptions> = options.into();
        let path = path("/api/v1/documents/entity/{}", &[("entityId", entity_id)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Smart search with natural language query parsing. The rows are in `documents`.
    ///
    /// `GET /api/v1/documents/search`
    pub async fn search(
        self,
        query: &str,
        options: impl Into<Option<SearchDocumentsOptions>>,
    ) -> Result<DocumentSearchResponse> {
        let options: Option<SearchDocumentsOptions> = options.into();
        let path = "/api/v1/documents/search";
        let mut qs = Query::new();
        qs.push("query", query);
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get latest document metrics from a source type. The rows are in `documents`.
    ///
    /// `GET /api/v1/documents/source/{source}`
    pub async fn by_source(
        self,
        source: &str,
        options: impl Into<Option<GetBySourceOptions>>,
    ) -> Result<DocumentSearchResponse> {
        let options: Option<GetBySourceOptions> = options.into();
        let path = path("/api/v1/documents/source/{}", &[("source", source)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get AI-curated news story clusters.
    ///
    /// `GET /api/v1/documents/stories`
    pub async fn stories(
        self,
        options: impl Into<Option<GetStoriesOptions>>,
    ) -> Result<Vec<Story>> {
        let options: Option<GetStoriesOptions> = options.into();
        let path = "/api/v1/documents/stories";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get_list(path, qs.pairs()).await
    }

    /// Get the full detail of one story by cluster ID: a flat object, not a preview envelope.
    ///
    /// The text fields are AI-written markdown; `narrative_body` cites its sources as `[docN]`,
    /// which `citation_links` maps to article URLs. `timeline` holds dated updates, newest first
    /// and empty when the story has none.
    ///
    /// `GET /api/v1/documents/stories/{clusterId}`
    pub async fn story_detail(self, cluster_id: &str) -> Result<StoryDetail> {
        let path = path("/api/v1/documents/stories/{}", &[("clusterId", cluster_id)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Free-text search across the AI-curated stories, newest first.
    ///
    /// The query is parsed like `client.documents().search()`: explicit entity ids first, then entities
    /// recognised in the text, then the remaining words as keywords that must all appear in the
    /// story's own title or summary. The rows are the same `Story` shape `client.documents().stories()` returns, so an `id` can go straight to `client.documents().story_detail()`.
    ///
    /// `GET /api/v1/documents/stories/search`
    pub async fn search_stories(self, options: &SearchStoriesOptions) -> Result<Vec<Story>> {
        let path = "/api/v1/documents/stories/search";
        let mut qs = Query::new();
        qs.push_options(Some(options))?;
        self.client.get_list(path, qs.pairs()).await
    }

    /// Get stories for a specific stock.
    ///
    /// `GET /api/v1/documents/stories/ticker/{ticker}`
    pub async fn stories_by_ticker(
        self,
        ticker: &str,
        options: impl Into<Option<GetStoriesByTickerOptions>>,
    ) -> Result<Vec<Story>> {
        let options: Option<GetStoriesByTickerOptions> = options.into();
        let path = path("/api/v1/documents/stories/ticker/{}", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get_list(&path, qs.pairs()).await
    }
}
