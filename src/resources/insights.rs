//! `client.insights()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.insights()`. API docs: <https://sentisense.ai/docs/api/insights/>
#[derive(Debug, Clone, Copy)]
pub struct Insights<'a> {
    client: &'a Client,
}

impl<'a> Insights<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get AI-generated insights for a specific stock, sorted by urgency then confidence.
    ///
    /// Returns the preview envelope: read the insights as `.data`. PRO callers get the
    /// full list with `isPreview: false`; free callers get the top 3 with `isPreview: true`
    /// and `totalCount` carrying the untruncated size.
    ///
    /// `GET /api/v1/insights/stock/{ticker}`
    pub async fn stock(
        self,
        ticker: &str,
        options: impl Into<Option<GetInsightsOptions>>,
    ) -> Result<PreviewResponse<Vec<Insight>>> {
        let options: Option<GetInsightsOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/insights/stock/{}", &[("ticker", &ticker_upper)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get AI insights for a stock within a date range.
    ///
    /// Returns the preview envelope: read the insights as `.data`. Free callers receive
    /// the top 3, PRO callers the full list. The server returns 400 if `startDate` is
    /// after `endDate`.
    ///
    /// `GET /api/v1/insights/stock/{ticker}/range`
    pub async fn stock_range(
        self,
        ticker: &str,
        options: &GetStockInsightsRangeOptions,
    ) -> Result<PreviewResponse<Vec<Insight>>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/insights/stock/{}/range",
            &[("ticker", &ticker_upper)],
        )?;
        let mut qs = Query::new();
        qs.push_options(Some(options))?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get AI-generated market-level insights, sorted by urgency then confidence.
    ///
    /// Returns the preview envelope: read the insights as `.data`. PRO callers get the
    /// full list with `isPreview: false`; free callers get the top 5 with `isPreview: true`
    /// and `totalCount` carrying the untruncated size.
    ///
    /// `GET /api/v1/insights/market`
    pub async fn market(self) -> Result<PreviewResponse<Vec<Insight>>> {
        let path = "/api/v1/insights/market";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }

    /// Get the latest AI insights across all tracked stocks, newest first.
    ///
    /// Returns the preview envelope: read the insights as `.data`. Free callers receive
    /// the top 5, PRO callers up to `limit` (clamped to 1-200).
    ///
    /// `GET /api/v1/insights/latest`
    pub async fn latest(
        self,
        options: impl Into<Option<GetLatestInsightsOptions>>,
    ) -> Result<PreviewResponse<Vec<Insight>>> {
        let options: Option<GetLatestInsightsOptions> = options.into();
        let path = "/api/v1/insights/latest";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get personalized insights for the authenticated user.
    ///
    /// Biased toward the user's watchlist and portfolio when available; falls back
    /// to market-level insights otherwise. API key authentication required.
    /// Returns the preview envelope: read the insights as `.data`.
    ///
    /// `GET /api/v1/insights/user`
    pub async fn user(
        self,
        options: impl Into<Option<GetUserInsightsOptions>>,
    ) -> Result<PreviewResponse<Vec<Insight>>> {
        let options: Option<GetUserInsightsOptions> = options.into();
        let path = "/api/v1/insights/user";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get available insight types for a specific stock.
    /// API key required.
    ///
    /// Returns an array of insight type strings (e.g., `["sentiment_shift", "options_activity"]`).
    ///
    /// `GET /api/v1/insights/stock/{ticker}/types`
    pub async fn types(self, ticker: &str) -> Result<Vec<String>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/insights/stock/{}/types",
            &[("ticker", &ticker_upper)],
        )?;
        let qs = Query::new();
        self.client.get_list(&path, qs.pairs()).await
    }
}
