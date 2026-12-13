//! `client.indexes()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Indexes: composite scalars tracked over time, each blending its own inputs
/// into one number on a stated scale. Every index answers on the same envelope,
/// so you write one renderer and get every current and future SentiSense index.
///
/// Two archetypes share that envelope. A **basket** index weight-averages
/// tracked entities and fills `constituents` / `basketSize` / `coverage` /
/// `totalMentions`; a **composite** index is built from signals instead and
/// returns `None` for all four by construction. See `IndexSnapshot`.
///
/// See IndexSnapshot.
///
/// Reached with `client.indexes()`. API docs: <https://sentisense.ai/docs/api/indexes/>
#[derive(Debug, Clone, Copy)]
pub struct Indexes<'a> {
    client: &'a Client,
}

impl<'a> Indexes<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List every index the platform publishes: id, display name, one-line
    /// description, the scale it lives on, its access tier, and where its richest
    /// view lives.
    ///
    /// Iterate this rather than hardcoding ids. Every `indexId` it advertises
    /// resolves on `get` and `history`.
    ///
    /// `GET /api/v1/indexes`
    pub async fn list(self) -> Result<IndexListResponse> {
        let path = "/api/v1/indexes";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }

    /// Latest reading for one index.
    ///
    /// Check `constituents` for `None` before iterating: it is `None` on a
    /// composite index like `market-mood`, which has no constituents by
    /// construction. For Market Mood this is the narrowed view; the phase band,
    /// weekly change, per-signal breakdown and per-sector map live on
    /// `client.market_mood().get()`, and both report the same headline number.
    ///
    /// `GET /api/v1/indexes/{indexId}`
    ///
    /// - `index_id`: slug from `list`, e.g. `"fed-sentiment"`.
    pub async fn get(self, index_id: &str) -> Result<IndexSnapshot> {
        let path = path("/api/v1/indexes/{}", &[("indexId", index_id)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Historical scalar series for one index, for charting.
    ///
    /// Thin or low-coverage buckets are withheld, so the series can be shorter
    /// than `days` and can contain gaps. Plot against each point's `date`.
    ///
    /// `GET /api/v1/indexes/{indexId}/history`
    ///
    /// - `index_id`: slug from `list`.
    /// - `days`: days of history to return. Defaults to the API's own 180.
    pub async fn history(self, index_id: &str, days: Option<i64>) -> Result<IndexHistoryResponse> {
        let path = path("/api/v1/indexes/{}/history", &[("indexId", index_id)])?;
        let mut qs = Query::new();
        qs.push_opt("days", days);
        self.client.get(&path, qs.pairs()).await
    }
}
