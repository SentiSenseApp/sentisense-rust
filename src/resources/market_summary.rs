//! `client.market_summary()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.market_summary()`. API docs: <https://sentisense.ai/docs/api/market-summary/>
#[derive(Debug, Clone, Copy)]
pub struct MarketSummaryResource<'a> {
    client: &'a Client,
}

impl<'a> MarketSummaryResource<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get the AI-generated market summary with headline and analysis.
    ///
    /// `GET /api/v1/market-summary`
    pub async fn get(self) -> Result<MarketSummary> {
        let path = "/api/v1/market-summary";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }
}
