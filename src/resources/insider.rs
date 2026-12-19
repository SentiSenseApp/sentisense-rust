//! `client.insider()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.insider()`. API docs: <https://sentisense.ai/docs/api/insider-trading/>
#[derive(Debug, Clone, Copy)]
pub struct Insider<'a> {
    client: &'a Client,
}

impl<'a> Insider<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get market-wide insider activity: top buys and sells aggregated by ticker.
    ///
    /// PRO-gated. Free-tier users receive a preview (top 5 per direction)
    /// with `isPreview: true` in the response.
    ///
    /// `GET /api/v1/insider/activity`
    pub async fn activity(
        self,
        options: impl Into<Option<GetInsiderOptions>>,
    ) -> Result<PreviewResponse<Option<InsiderActivityResponse>>> {
        let options: Option<GetInsiderOptions> = options.into();
        let path = "/api/v1/insider/activity";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get individual insider transactions for a specific stock, newest first.
    ///
    /// PRO-gated. Free users receive a preview of the top 5 transactions.
    ///
    /// Pass `limit` for only the newest rows of the window: `totalCount` on the envelope then
    /// holds the number of rows in the whole window, on every tier. The server caps `limit` at
    /// 1000. Omit it for every row in the window. An older server ignores `limit` and returns
    /// every row in the window, with no `totalCount`.
    ///
    /// `GET /api/v1/insider/trades/{ticker}`
    pub async fn trades(
        self,
        ticker: &str,
        options: impl Into<Option<GetInsiderTradesOptions>>,
    ) -> Result<PreviewResponse<Vec<InsiderTrade>>> {
        let options: Option<GetInsiderTradesOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/insider/trades/{}", &[("ticker", &ticker_upper)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get cluster buy signals: stocks where 3+ distinct insiders bought recently.
    ///
    /// PRO-gated. Free users receive a preview of the top 3 signals.
    ///
    /// `GET /api/v1/insider/cluster-buys`
    pub async fn cluster_buys(
        self,
        options: impl Into<Option<GetInsiderOptions>>,
    ) -> Result<PreviewResponse<Vec<ClusterBuy>>> {
        let options: Option<GetInsiderOptions> = options.into();
        let path = "/api/v1/insider/cluster-buys";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }
}
