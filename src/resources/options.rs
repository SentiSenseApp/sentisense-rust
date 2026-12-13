//! `client.options()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Market-wide options intelligence.
///
/// Per-ticker options live on `client.stocks` (`options_summary`, `options_history`),
/// next to everything else keyed by a symbol. This resource holds the surfaces that have no
/// ticker at all, the same split the market-wide mood and screener resources use.
///
/// Reached with `client.options()`. API docs: <https://sentisense.ai/docs/api/options/>
#[derive(Debug, Clone, Copy)]
pub struct Options<'a> {
    client: &'a Client,
}

impl<'a> Options<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get the market-wide options radar: where implied volatility, put/call flow and skew are
    /// unusual today, ranked.
    ///
    /// End of day, not live. `asOf` is the latest completed session and the build refreshes the
    /// following morning, so this is positioning, not a quote feed.
    ///
    /// **The response carries two separately-ranked boards.** `data.rows` is the covered stock
    /// universe and `data.etfRows` is the covered ETF universe. Do not merge them: each row's
    /// readings are percentiles of that ticker's own trailing history, so a rank built across
    /// both boards compares numbers measured against different baselines. The aggregates are
    /// split the same way, with the `etf`-prefixed fields describing the ETF board alone.
    ///
    /// `data` is `None` before the first nightly build populates it, which is a cold-start
    /// state rather than an error.
    ///
    /// Tiering: a PRO key receives every row. A FREE key receives the top 25 rows of each board
    /// and the top 3 session highlights of each board, plus every aggregate for both boards, with
    /// `isPreview` true and the envelope's `totalCount` reporting the full stock board;
    /// `data.etfTotalCount` does the same for the ETF board.
    ///
    /// Drill into any row with `client.stocks().options_summary(ticker)` for its full dossier,
    /// or `client.stocks().options_history(ticker)` to chart how a reading has trended.
    ///
    /// `GET /api/v1/options/overview`
    pub async fn overview(self) -> Result<PreviewResponse<Option<OptionsOverview>>> {
        let path = "/api/v1/options/overview";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }
}
