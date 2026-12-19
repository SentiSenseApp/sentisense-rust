//! Consumer Pulse measures attention to products and brands.

use crate::client::Client;
use crate::error::Result;
use crate::request::{path, Query};
use crate::types::*;

/// Consumer Pulse: product attention and brand mentions as signals for public companies.
/// These readings measure attention and do not recommend purchases.
#[derive(Debug, Clone, Copy)]
pub struct Pulse<'a> {
    client: &'a Client,
}

impl<'a> Pulse<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Consumer Pulse: trending products or companies by changes in attention.
    ///
    /// Both spikes and declines qualify. This measures product attention as a signal
    /// for public companies, without recommending purchases. The
    /// `client.trackers().get("trending-products", None)` tracker ranks products
    /// by mention volume and weekly growth. This ranking combines multiple sources
    /// and puts unusual changes first.
    ///
    /// `GET /api/v1/pulse/trending`
    pub async fn trending(
        self,
        options: impl Into<Option<PulseTrendingOptions>>,
    ) -> Result<PulseTrending> {
        let mut qs = Query::new();
        qs.push_options(options.into().as_ref())?;
        self.client.get("/api/v1/pulse/trending", qs.pairs()).await
    }

    /// Consumer Pulse: product attention and brand mentions for a stock.
    ///
    /// Product attention is a signal for public companies. The list does not
    /// recommend products or investments.
    ///
    /// `GET /api/v1/pulse/stocks/{ticker}`
    pub async fn stock_products(
        self,
        ticker: &str,
        options: impl Into<Option<PulseStockProductsOptions>>,
    ) -> Result<PulseStockProducts> {
        let path = path("/api/v1/pulse/stocks/{}", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(options.into().as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Consumer Pulse: brand mentions and product attention for a company.
    ///
    /// Pass a company ticker or slug. Attention to its products can inform
    /// research on public companies and does not recommend purchases.
    ///
    /// `GET /api/v1/pulse/companies/{handle}/social`
    pub async fn company_social(
        self,
        handle: &str,
        options: impl Into<Option<PulseCompanySocialOptions>>,
    ) -> Result<PulseCompanySocial> {
        let path = path("/api/v1/pulse/companies/{}/social", &[("handle", handle)])?;
        let mut qs = Query::new();
        qs.push_options(options.into().as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Consumer Pulse: product attention rows, not entity records, for slugs or tickers.
    ///
    /// These rows measure attention as a signal for public companies and do
    /// not recommend purchases. The list is sent in one request. More than
    /// 10 distinct entities on FREE or 60 on PRO returns `too_many_ids`.
    ///
    /// `GET /api/v1/pulse/entities`
    pub async fn entities<S: AsRef<str>>(
        self,
        ids: &[S],
        options: impl Into<Option<PulseEntitiesOptions>>,
    ) -> Result<PulseEntities> {
        let mut qs = Query::new();
        qs.push_list("ids", ids);
        qs.push_options(options.into().as_ref())?;
        self.client.get("/api/v1/pulse/entities", qs.pairs()).await
    }

    /// Consumer Pulse: product attention and brand mentions for newly discovered names.
    ///
    /// Recent discoveries help track attention to products as a signal for
    /// public companies. They do not recommend purchases.
    ///
    /// `GET /api/v1/pulse/discoveries`
    pub async fn discoveries(
        self,
        options: impl Into<Option<PulseDiscoveriesOptions>>,
    ) -> Result<PulseDiscoveries> {
        let mut qs = Query::new();
        qs.push_options(options.into().as_ref())?;
        self.client
            .get("/api/v1/pulse/discoveries", qs.pairs())
            .await
    }
}
