//! `client.analyst()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Wall Street analyst coverage: aggregate price targets, recommendation distribution,
/// recent upgrade/downgrade actions, and forward EPS estimates with earnings surprise history.
///
/// Free users receive the price target band (low/mean/high + analyst count + consensus label)
/// in full -- it powers the public projection cone. The buy/hold/sell distribution counts
/// and full action/estimate history are PRO-only.
///
/// Reached with `client.analyst()`. API docs: <https://sentisense.ai/docs/api/analyst-ratings/>
#[derive(Debug, Clone, Copy)]
pub struct Analyst<'a> {
    client: &'a Client,
}

impl<'a> Analyst<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get the aggregate Wall Street consensus for a ticker. Returns 404 if no
    /// coverage exists.
    ///
    /// `GET /api/v1/analyst/{ticker}/consensus`
    pub async fn consensus(
        self,
        ticker: &str,
    ) -> Result<PreviewResponse<Option<AnalystConsensus>>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/analyst/{}/consensus", &[("ticker", &ticker_upper)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Get daily consensus observations, ordered by `snapshotDate` ascending.
    /// Each row describes the target fields as observed on that date. When
    /// `countsObserved` is `false`, the vendor panel did not come back that day and the
    /// distribution counts are carried forward.
    ///
    /// A PRO key receives the requested window. A FREE key receives the last 30 days;
    /// `targetMedian`, `recommendationMean`, and the five distribution fields are `None`.
    /// The envelope's `totalCount` still sizes the full requested window.
    ///
    /// `GET /api/v1/analyst/{ticker}/consensus/history`
    pub async fn consensus_history(
        self,
        ticker: &str,
        options: impl Into<Option<GetAnalystConsensusHistoryOptions>>,
    ) -> Result<PreviewResponse<Option<AnalystConsensusHistory>>> {
        let options: Option<GetAnalystConsensusHistoryOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/analyst/{}/consensus/history",
            &[("ticker", &ticker_upper)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get factual call history as recorded when a stock moved 20% or more over five
    /// sessions, newest move first by `moveEndDate`.
    ///
    /// PRO receives full moves and calls. FREE receives the newest move with up to five
    /// calls and all move-level counts intact. The envelope's `totalCount` counts all
    /// available moves before the limit. A known stock with no qualifying move returns
    /// an empty `moves` array. Each call includes `analystName`: it is `None`, never
    /// absent, when the publisher named nobody.
    ///
    /// `GET /api/v1/analyst/{ticker}/called-it`
    pub async fn called_it(
        self,
        ticker: &str,
        options: impl Into<Option<GetAnalystCalledItOptions>>,
    ) -> Result<PreviewResponse<Option<AnalystCalledIt>>> {
        let options: Option<GetAnalystCalledItOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/analyst/{}/called-it", &[("ticker", &ticker_upper)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get recent analyst upgrade/downgrade actions for a ticker, newest first.
    /// Free users receive the 3 most recent.
    ///
    /// Each row carries `priceTarget`, the target the firm stated with the action, and
    /// `priorPriceTarget`, the target it moved from (PRO; `None` on free preview rows,
    /// `None` when the firm stated none or kept its target unchanged).
    ///
    /// `GET /api/v1/analyst/{ticker}/actions`
    pub async fn actions(
        self,
        ticker: &str,
        options: impl Into<Option<GetAnalystActionsOptions>>,
    ) -> Result<PreviewResponse<Vec<AnalystAction>>> {
        let options: Option<GetAnalystActionsOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/analyst/{}/actions", &[("ticker", &ticker_upper)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get forward EPS estimates and earnings surprise history for a ticker.
    /// Free users receive 1 estimate (current quarter) plus the 2 most recent surprises.
    ///
    /// `GET /api/v1/analyst/{ticker}/estimates`
    pub async fn estimates(
        self,
        ticker: &str,
    ) -> Result<PreviewResponse<Option<AnalystEstimatesResponse>>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/analyst/{}/estimates", &[("ticker", &ticker_upper)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Get market-wide recent analyst actions across all covered tickers, newest first.
    ///
    /// Returns the newest page, up to 50 rows, on every tier. The API's `limit`, `offset` and
    /// `actionTypes` parameters are not on [`GetAnalystMarketActivityOptions`] in this
    /// version, so later pages cannot be requested through this method.
    ///
    /// Rows carry the same `priceTarget` and `priorPriceTarget` as `actions` (PRO; `None` on
    /// every free row). This feed does not check for stock splits, so for a stock that split
    /// inside the window, read its targets from `actions`.
    ///
    /// `GET /api/v1/analyst/activity`
    pub async fn market_activity(
        self,
        options: impl Into<Option<GetAnalystMarketActivityOptions>>,
    ) -> Result<PreviewResponse<Vec<AnalystAction>>> {
        let options: Option<GetAnalystMarketActivityOptions> = options.into();
        let path = "/api/v1/analyst/activity";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get who covers a ticker and what they most recently said, grouped by firm, most
    /// recently active firm first.
    ///
    /// This is the one-call answer to "who covers AMD and what do they say". Each row in
    /// `data.coverage` is a firm, the individual analysts we can name on that firm's desk,
    /// that firm's most recent price target note, and that firm's most recent rating action.
    ///
    /// A PRO key receives every firm. A FREE key receives the 5 most recently active firms
    /// with every response-level count intact, so the counts describe the full window even
    /// when the rows do not.
    ///
    /// Two shapes to read rather than assume. **A firm can cover a stock without publishing
    /// a price target**, because coverage means a note or a rating action in the window: that
    /// row carries `noteCount: 0`, a `None` `latestNote` and a populated `firmRating`, so
    /// read `noteCount` on the row instead of expecting a note. And **not every note names
    /// its analyst**, at a rate that is a property of the publisher and varies enormously by
    /// ticker, so a firm can appear with an empty `analysts` array and a non-zero
    /// `noteCount`, and `latestNote.analyst` can be `None`. Read `attributedNoteCount` and
    /// `unattributedNoteCount` off the response you received rather than hardcoding a rate.
    ///
    /// `firmRating` belongs to the firm, not to a person: rating actions are published at
    /// firm level with no individual attached.
    ///
    /// Each named analyst carries the `slug` that addresses `profile` and
    /// `calls`, so a coverage response is the natural entry point into a person.
    ///
    /// `GET /api/v1/analyst/{ticker}/coverage`
    pub async fn coverage(
        self,
        ticker: &str,
        options: impl Into<Option<GetAnalystCoverageOptions>>,
    ) -> Result<PreviewResponse<Option<AnalystCoverage>>> {
        let options: Option<GetAnalystCoverageOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/analyst/{}/coverage", &[("ticker", &ticker_upper)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get one analyst: the firms they have published under, the window of notes we hold at
    /// each, and the tickers they cover. Fails with `Error::NotFound` when the slug matches no
    /// analyst.
    ///
    /// A PRO key receives the full book. A FREE key receives the profile with
    /// `data.coverage` truncated to the 5 most recently covered tickers, and the envelope's
    /// `totalCount` reporting how many there are in full.
    ///
    /// `firstSeen` and `lastSeen` are observation windows, not employment dates: they bound
    /// the notes we hold from that analyst at that firm. `mostRecentFirm` says where they
    /// last published, not where they work today. Do not render either as a hire or
    /// departure date.
    ///
    /// This is call history, not a scorecard. There is no accuracy score, hit rate or
    /// ranking here, and nothing in the response should be read as a rating of the person.
    ///
    /// `GET /api/v1/analyst/people/{slug}`
    ///
    /// - `slug`: Analyst slug, lowercased and hyphenated (e.g. `"dan-ives"`). You do not have to guess one: every named analyst in a `coverage` response carries it.
    pub async fn profile(self, slug: &str) -> Result<PreviewResponse<Option<AnalystProfile>>> {
        let path = path("/api/v1/analyst/people/{}", &[("slug", slug)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Get one analyst's price target notes, newest first, paged. Fails with `Error::NotFound`
    /// when the slug matches no analyst, which keeps "this analyst has published nothing we
    /// hold" (an empty page) distinguishable from "this analyst does not exist".
    ///
    /// Ordered by published date descending with the row id as the final tie-break, a total
    /// order, so walking the history with `offset` never drops or repeats a row. That
    /// matters more than it looks: a single roundup article carries several of one analyst's
    /// notes at an identical timestamp.
    ///
    /// A FREE key receives the first 25 rows as a complete response (`isPreview: false`);
    /// asking for a larger `limit` or an `offset` past row 25 returns the free in-allowance
    /// slice with `previewReason: "PRO_REQUIRED"`. A PRO key pages the whole history. The
    /// envelope's `totalCount` is the analyst's whole attributed history rather than the page
    /// size, so `offset + data.len() < totalCount` tells you another page is available.
    ///
    /// Dates are day granularity on purpose. Publisher timestamps are not comparable across
    /// sources, so a time of day would advertise precision the data does not have.
    ///
    /// `GET /api/v1/analyst/people/{slug}/calls`
    pub async fn calls(
        self,
        slug: &str,
        options: impl Into<Option<GetAnalystCallsOptions>>,
    ) -> Result<PreviewResponse<Vec<AnalystCall>>> {
        let options: Option<GetAnalystCallsOptions> = options.into();
        let path = path("/api/v1/analyst/people/{}/calls", &[("slug", slug)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }
}
