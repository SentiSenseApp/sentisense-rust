//! `client.politicians()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.politicians()`. API docs: <https://sentisense.ai/docs/api/politicians/>
#[derive(Debug, Clone, Copy)]
pub struct Politicians<'a> {
    client: &'a Client,
}

impl<'a> Politicians<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get recent congressional STOCK Act trading activity across all politicians.
    ///
    /// PRO-gated. Free-tier users receive a preview (top 5 trades)
    /// with `isPreview: true` in the response.
    ///
    /// The feed is longer than one response: a default 90-day window is routinely well over a
    /// thousand disclosures, and without `limit` the server sends the first 200 with no marker
    /// that it stopped. `totalCount` on the envelope is the real size on every tier, so page
    /// with `limit` and `offset` rather than reading `data.len()` as the total.
    ///
    /// ```no_run
    /// # async fn run(client: sentisense::Client) -> sentisense::Result<()> {
    /// use sentisense::types::GetPoliticianActivityOptions;
    ///
    /// let first = client
    ///     .politicians()
    ///     .activity(GetPoliticianActivityOptions::new().limit(100))
    ///     .await?;
    /// let total = first.total_count.unwrap_or(first.data.len() as i64);
    /// let mut offset = 100;
    /// while offset < total {
    ///     let page = client
    ///         .politicians()
    ///         .activity(GetPoliticianActivityOptions::new().limit(100).offset(offset))
    ///         .await?;
    ///     // ... page.data
    ///     offset += 100;
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// `GET /api/v1/politicians/activity`
    pub async fn activity(
        self,
        options: impl Into<Option<GetPoliticianActivityOptions>>,
    ) -> Result<PreviewResponse<Vec<CongressTrade>>> {
        let options: Option<GetPoliticianActivityOptions> = options.into();
        let path = "/api/v1/politicians/activity";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get congressional trades for a specific stock.
    ///
    /// PRO-gated. Free users receive a preview of the top 3 trades.
    ///
    /// `GET /api/v1/politicians/filings/{ticker}`
    pub async fn filings(
        self,
        ticker: &str,
        options: impl Into<Option<GetPoliticiansOptions>>,
    ) -> Result<PreviewResponse<Vec<CongressTrade>>> {
        let options: Option<GetPoliticiansOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/politicians/filings/{}",
            &[("ticker", &ticker_upper)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Discover tracked members of Congress and the page slug identifying each, so you
    /// can find who to query without knowing slugs upfront.
    ///
    /// Summary only, no trade data; use `member` for a member's filings.
    ///
    /// Unlike `members`, this includes members who have **left Congress**, carrying
    /// `former` and `servedUntil`. That roster lists who currently holds office, so a
    /// former member is otherwise reachable only if you already know their slug.
    ///
    /// Requires an API key but does not consume monthly quota (per-minute rate limits
    /// still apply), and is not tier-gated. Returns the unwrapped list payload.
    ///
    /// `GET /api/v1/politicians/directory`
    pub async fn directory(
        self,
        options: impl Into<Option<GetPoliticianDirectoryOptions>>,
    ) -> Result<Option<PoliticianDirectory>> {
        let options: Option<GetPoliticianDirectoryOptions> = options.into();
        let path = "/api/v1/politicians/directory";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        let response: PoliticianDirectoryResponse = self.client.get(path, qs.pairs()).await?;
        Ok(response.data)
    }

    /// Get all tracked politicians with trading summary statistics.
    ///
    /// PRO-gated. Free users receive a preview of the top 5 members.
    ///
    /// Serves only members currently in office. Use `directory` to enumerate
    /// everyone tracked, former members included.
    ///
    /// `GET /api/v1/politicians/members`
    pub async fn members(self) -> Result<PreviewResponse<Vec<PoliticianSummary>>> {
        let path = "/api/v1/politicians/members";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }

    /// Get detailed profile for a single politician: summary, recent trades, top tickers.
    ///
    /// PRO-gated. Free users receive a preview-wrapped response.
    ///
    /// `data.recentTrades` is one page of the member's history, not all of it. Most members
    /// have a few dozen disclosures and arrive complete in the default page; a handful have
    /// thousands. `totalCount` on the envelope is the size of the whole history on every
    /// tier, so page with `limit` and `offset` rather than reading `recentTrades.len()` as
    /// the total. `data.profile` and `data.topTickers` describe the whole history whatever
    /// page you ask for, so `profile.totalTrades` does not shrink with a small `limit`.
    ///
    /// ```no_run
    /// # async fn run(client: sentisense::Client) -> sentisense::Result<()> {
    /// use sentisense::types::GetPoliticianMemberOptions;
    ///
    /// let opts = GetPoliticianMemberOptions::new().limit(500);
    /// let first = client.politicians().member("Ro-Khanna", opts).await?;
    /// let total = first.total_count.unwrap_or(0);
    /// let mut offset = 500;
    /// while offset < total {
    ///     let opts = GetPoliticianMemberOptions::new().limit(500).offset(offset);
    ///     let page = client.politicians().member("Ro-Khanna", opts).await?;
    ///     // ... page.data.map(|d| d.recent_trades)
    ///     offset += 500;
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// `GET /api/v1/politicians/member/{slug}`
    pub async fn member(
        self,
        slug: &str,
        options: impl Into<Option<GetPoliticianMemberOptions>>,
    ) -> Result<PreviewResponse<Option<PoliticianDetail>>> {
        let options: Option<GetPoliticianMemberOptions> = options.into();
        let path = path("/api/v1/politicians/member/{}", &[("slug", slug)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }
}
