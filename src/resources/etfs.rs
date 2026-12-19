//! `client.etfs()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// ETF discovery, composition (holdings), and holdings-weighted aggregate views.
///
/// Funds aren't rated by analysts directly, don't have insiders of their own, and
/// may not get many direct news mentions -- but the companies inside them do. The
/// aggregate endpoints synthesize fund-level views from each constituent's per-stock
/// data, weighted by allocation, with a coverage block so consumers see how much of
/// the fund's AUM the underlying data covered.
///
/// Beta as of 2026-05-15: starting with a limited set of widely-traded funds.
///
/// Reached with `client.etfs()`. API docs: <https://sentisense.ai/docs/api/etfs/>
#[derive(Debug, Clone, Copy)]
pub struct Etfs<'a> {
    client: &'a Client,
}

impl<'a> Etfs<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List every ETF tracked by SentiSense, sorted by ticker.
    ///
    /// `GET /api/v1/etfs`
    pub async fn list(self) -> Result<Vec<EtfInfo>> {
        let path = "/api/v1/etfs";
        let qs = Query::new();
        self.client.get_list(path, qs.pairs()).await
    }

    /// Get the quote snapshot for an ETF: price, day and 52-week range, volume, dividend
    /// yield, AUM, expense ratio, NAV and inception date.
    ///
    /// Fails with a 400 `Error::Api` whose `code` is `"ticker_is_not_etf"` when the symbol is a
    /// stock (use `stocks().quote()` for those), and a `Error::NotFound` when there is no
    /// price data for the fund.
    ///
    /// `GET /api/v1/etfs/{ticker}/quote`
    pub async fn quote(self, ticker: &str) -> Result<EtfQuote> {
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/etfs/{}/quote", &[("ticker", &ticker_upper)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Get the full holdings composition for an ETF, including per-holding weights
    /// and freshness metadata. Returns 404 for unknown ETFs or commodity-only funds.
    ///
    /// `GET /api/v1/etfs/{ticker}/holdings`
    pub async fn holdings(self, ticker: &str) -> Result<EtfHoldings> {
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/etfs/{}/holdings", &[("ticker", &ticker_upper)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Get the holdings-weighted analyst consensus for an ETF, including the
    /// top per-holding contributors that drive the weighted upside.
    ///
    /// `GET /api/v1/etfs/{ticker}/aggregates/analyst`
    pub async fn analyst_aggregate(
        self,
        ticker: &str,
    ) -> Result<PreviewResponse<Option<EtfAnalystAggregate>>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/etfs/{}/aggregates/analyst",
            &[("ticker", &ticker_upper)],
        )?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Get the holdings-weighted SEC Form 4 insider aggregate for an ETF over a
    /// configurable trailing window, including per-holding `topContributors` with
    /// signed contribution to the weighted headline.
    ///
    /// `GET /api/v1/etfs/{ticker}/aggregates/insider`
    pub async fn insider_aggregate(
        self,
        ticker: &str,
        options: impl Into<Option<GetEtfInsiderAggregateOptions>>,
    ) -> Result<PreviewResponse<Option<EtfInsiderAggregate>>> {
        let options: Option<GetEtfInsiderAggregateOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/etfs/{}/aggregates/insider",
            &[("ticker", &ticker_upper)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get two SentiSense Score readings side-by-side: `constituentsWeighted`
    /// (precomputed daily weighted average across the fund's holdings) and `direct`
    /// (score from mentions of the fund's own ticker). The two can diverge, and the
    /// gap is itself information.
    ///
    /// `GET /api/v1/etfs/{ticker}/aggregates/sentiment`
    pub async fn sentiment_aggregate(
        self,
        ticker: &str,
    ) -> Result<PreviewResponse<Option<EtfSentimentAggregate>>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/etfs/{}/aggregates/sentiment",
            &[("ticker", &ticker_upper)],
        )?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }
}
