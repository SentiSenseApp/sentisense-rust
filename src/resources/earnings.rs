//! `client.earnings()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Earnings: what a company actually reported, after the fact.
///
/// A quarter's results arrive as a press release, a filing, and a call, none of
/// which is a data structure. `summaries` is the assembled version, one
/// object per fiscal quarter, and `recent` is the cross-ticker view of
/// who reported lately. Pair them to drive a post-earnings sweep: list the
/// window, then pull each ticker's analysis report.
///
/// The forward-looking half of the family lives on `client.calendar().earnings()`,
/// which covers scheduled dates and consensus EPS rather than results.
///
/// See EarningsQuarter.
///
/// Reached with `client.earnings()`. API docs: <https://sentisense.ai/docs/api/earnings/>
#[derive(Debug, Clone, Copy)]
pub struct Earnings<'a> {
    client: &'a Client,
}

impl<'a> Earnings<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Per-quarter earnings analysis report for one ticker, newest first.
    ///
    /// Each quarter carries the editorial headline, the KPI cards that matter for
    /// that company with year-over-year deltas, the guidance language as
    /// management phrased it, and a summary of the earnings call.
    ///
    /// Branch on `isPreview`: a PRO key receives every hydrated quarter in full, a
    /// FREE key receives the latest quarter shaped rather than truncated.
    /// `totalCount` on the envelope counts indexed quarters on both tiers. The
    /// returned array can be shorter when a body is unavailable or limit cuts it.
    /// Older responses may omit the count. `EarningsQuarter` documents
    /// which fields each tier carries.
    ///
    /// A quarter typically appears within 48 hours of the company reporting, and
    /// the call summary can arrive after the press-release content for the same
    /// quarter, so read `generatedAt` and `transcriptGeneratedAt` rather than
    /// assuming a fixed lag. A ticker with no stored quarter answers with an empty
    /// `data` array, not a 404.
    ///
    /// The envelope `ticker` names the listing the per-share figures are quoted
    /// for: `"BRK.B"` for `BRK-A`, `"GOOGL"` for `GOOG`.
    ///
    /// Use canonical ticker symbols: `GOOGL` (not `GOOG`), `BRK.B` (not `BRK-B`).
    ///
    /// `GET /api/v1/stocks/{ticker}/earnings-summaries`
    pub async fn summaries(
        self,
        ticker: &str,
        options: impl Into<Option<GetEarningsSummariesOptions>>,
    ) -> Result<EarningsSummariesResponse> {
        let options: Option<GetEarningsSummariesOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/stocks/{}/earnings-summaries",
            &[("ticker", &ticker_upper)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Which covered companies reported on or after `today - days`, newest first.
    ///
    /// Every API key receives the full window it asks for, so `isPreview` is
    /// always `false` here. The window is bounded by `reportDate`, so a quarter
    /// reported inside it appears even when its call summary lands later, and an
    /// empty `data` array means nobody in the covered set reported in that window.
    ///
    /// This is the backward-looking feed; `client.calendar().earnings()` is the
    /// forward-looking one.
    ///
    /// `GET /api/v1/earnings/recent`
    pub async fn recent(
        self,
        options: impl Into<Option<GetRecentEarningsOptions>>,
    ) -> Result<PreviewResponse<Vec<RecentEarningsEntry>>> {
        let options: Option<GetRecentEarningsOptions> = options.into();
        let path = "/api/v1/earnings/recent";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Measured price reactions to a ticker's last earnings reports, newest first.
    ///
    /// Use this after `recent` when you need one company's realized
    /// post-report history. `client.calendar().earnings()` is the forward-looking
    /// schedule instead. This endpoint returns its payload directly, without a
    /// preview envelope, and every API key receives the full series.
    ///
    /// `timing` is always present on each row and can be `None` when the reacting
    /// session was inferred rather than observed.
    ///
    /// `GET /api/v1/stocks/{ticker}/earnings/reactions`
    pub async fn reactions(self, ticker: &str) -> Result<EarningsReactionsResponse> {
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/stocks/{}/earnings/reactions",
            &[("ticker", &ticker_upper)],
        )?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Market-wide earnings outcomes and realized reaction statistics.
    ///
    /// Use this for aggregate beat, miss, inline, and post-report move rates.
    /// `recent` returns individual recent reports, while
    /// `client.calendar().earnings()` covers upcoming dates. The response uses
    /// the preview envelope, but every API key receives the full body and
    /// `isPreview` is always `false`.
    ///
    /// `baseline` and `deviation` are omitted for long-span windows, and rates can
    /// be `None` when their denominator is zero.
    ///
    /// `GET /api/v1/earnings/statistics`
    pub async fn statistics(
        self,
        options: impl Into<Option<GetEarningsStatisticsOptions>>,
    ) -> Result<PreviewResponse<Option<EarningsStatistics>>> {
        let options: Option<GetEarningsStatisticsOptions> = options.into();
        let path = "/api/v1/earnings/statistics";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Important recently reported and upcoming earnings in one ranking.
    ///
    /// Use this to prioritize a cross-ticker sweep. Follow reported rows with
    /// `reactions` for realized history; use `recent` for an
    /// unranked recent feed or `client.calendar().earnings()` for the broader
    /// forward schedule.
    ///
    /// A PRO key receives the full ranking. A FREE key receives the first three
    /// rows in each section with `totalInWindow` left intact. Optional row fields
    /// are omitted when null, so check them before use.
    ///
    /// `GET /api/v1/earnings/ranked`
    pub async fn ranked(
        self,
        options: impl Into<Option<GetRankedEarningsOptions>>,
    ) -> Result<PreviewResponse<Option<RankedEarnings>>> {
        let options: Option<GetRankedEarningsOptions> = options.into();
        let path = "/api/v1/earnings/ranked";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }
}
