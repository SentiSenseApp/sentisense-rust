//! `client.ontology()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.ontology()`. API docs: <https://sentisense.ai/docs/api/ontology/>
#[derive(Debug, Clone, Copy)]
pub struct Ontology<'a> {
    client: &'a Client,
}

impl<'a> Ontology<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get one ontology entity by its `urlSlug`, not a ticker.
    ///
    /// Returns who or what it is, its curated profile, 7-day average metrics and up to eight
    /// related entities, each with the relationship that ties it to this one. Find a
    /// `urlSlug` with [`search_entities`](Self::search_entities).
    ///
    /// `GET /api/v1/ontology/entities/{entityId}`
    pub async fn entity(self, entity_id: &str) -> Result<EntityDetail> {
        let path = path("/api/v1/ontology/entities/{}", &[("entityId", entity_id)])?;
        self.client.get(&path, &[]).await
    }

    /// Get popular ontology entities for search suggestions.
    ///
    /// `GET /api/v1/ontology/entities/popular`
    pub async fn popular_entities(self) -> Result<Vec<Entity>> {
        let path = "/api/v1/ontology/entities/popular";
        let qs = Query::new();
        self.client.get_list(path, qs.pairs()).await
    }

    /// Resolve a name, alias, ticker or slug to the entities we track, best match first.
    ///
    /// This is resolution, not enumeration: the query must be at least 2 characters and the
    /// result count is capped, so it answers "which handle did the user mean" rather than
    /// dumping the graph. Use it when someone typed "Tesla" and the rest of your code needs
    /// `TSLA`, or when you need the `urlSlug` an entity's metric series is addressed by.
    ///
    /// Returns a bare array, not a `PreviewResponse` envelope, and an empty array is the
    /// normal answer for a query that matches nothing.
    ///
    /// `GET /api/v1/ontology/entities/search`
    ///
    /// - `q`: What the user typed. At least 2 characters, or the API answers 400.
    pub async fn search_entities(
        self,
        q: &str,
        options: impl Into<Option<SearchEntitiesOptions>>,
    ) -> Result<Vec<EntitySearchResult>> {
        let options: Option<SearchEntitiesOptions> = options.into();
        let path = "/api/v1/ontology/entities/search";
        let mut qs = Query::new();
        qs.push("q", q);
        qs.push_options(options.as_ref())?;
        self.client.get_list(path, qs.pairs()).await
    }
}
