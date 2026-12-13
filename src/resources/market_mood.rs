//! `client.market_mood()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.market_mood()`. API docs: <https://sentisense.ai/docs/api/market-mood/>
#[derive(Debug, Clone, Copy)]
pub struct MarketMoodResource<'a> {
    client: &'a Client,
}

impl<'a> MarketMoodResource<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    ///
    /// `GET /api/v2/market-mood`
    pub async fn get(self, options: impl Into<Option<MarketMoodOptions>>) -> Result<MarketMood> {
        let options: Option<MarketMoodOptions> = options.into();
        let path = "/api/v2/market-mood";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get the per-sector sentiment rollup: the 11 GICS sectors, each measured against the
    /// market's own news-and-social tone.
    ///
    /// Compare sectors on `consensusVsMarket`, the gap between a sector's bullish-versus-bearish
    /// mention balance and the market's. Available on every tier with the same response; each
    /// call counts against the monthly quota. It is a daily precomputed snapshot, so `generatedAt`
    /// (epoch seconds) is its freshness.
    ///
    /// `GET /api/v1/sentiment/sectors`
    pub async fn sentiment_sectors(self) -> Result<SentimentSectors> {
        let path = "/api/v1/sentiment/sectors";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }

    /// Get market-wide sentiment breadth: each day's share of the covered US stocks leaning
    /// bullish, neutral or bearish, the tone analogue of an advance/decline line.
    ///
    /// `series` runs oldest to newest, and `latest` is the newest entry of `series`. Available on
    /// every tier with the same response; each call counts against the monthly quota. It is a daily
    /// precomputed snapshot, so `generatedAt` (epoch seconds) is its freshness.
    ///
    /// `GET /api/v1/sentiment/breadth`
    pub async fn sentiment_breadth(self) -> Result<SentimentBreadth> {
        let path = "/api/v1/sentiment/breadth";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }
}
