//! `client.news_signals()`.

use crate::client::Client;
use crate::error::Result;
use crate::request::{path, Query};
use crate::types::*;

/// Reached with `client.news_signals()`: daily counts of what our models read in news
/// headlines, per stock or entity and market-wide.
///
/// Event counts say what the day's headlines were about: our events model gives each headline
/// one event type, and seven categories group those types. Headline scores count the headlines
/// our decision models scored strongly for expressed uncertainty, promotional framing and
/// resolution stage. Both are counts per closed US Eastern day: no single headline's event type
/// or score is returned, and a headline score is not the SentiSense Score.
///
/// A PRO key receives the window asked for. A free key receives the last 7 closed days whatever
/// it asks for, with `is_preview` set. Each call counts against the monthly quota.
///
/// API docs: <https://sentisense.ai/docs/api/news-signals/>
#[derive(Debug, Clone, Copy)]
pub struct NewsSignals<'a> {
    client: &'a Client,
}

impl<'a> NewsSignals<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get daily news event counts for a stock or entity.
    ///
    /// Per closed US Eastern day: the news headlines tagged to the entity, how many our events
    /// model classified, how many report no event, and how many fall in each category (results,
    /// product news, analyst actions, deals, legal, people, macro). `data.categories` lists each
    /// category with the story event types it groups. Today is never served, and a day not
    /// counted yet is absent (`data.as_of` is the newest day served).
    ///
    /// Fails with [`Error::InvalidRequest`](crate::Error::InvalidRequest) before any request when
    /// `symbol` is empty, whitespace only, `"."` or `".."`.
    ///
    /// `GET /api/v2/metrics/entity/{entityId}/event-counts`
    ///
    /// - `symbol`: Ticker symbol (e.g. "AAPL") or entity urlSlug (e.g. "Jensen-Huang").
    /// - `options`: `days` (1 to 90, default 30), or `from` and `to` as `"YYYY-MM-DD"`.
    pub async fn event_counts(
        self,
        symbol: &str,
        options: impl Into<Option<NewsSignalsOptions>>,
    ) -> Result<PreviewResponse<Option<EventCounts>>> {
        let options: Option<NewsSignalsOptions> = options.into();
        let path = path(
            "/api/v2/metrics/entity/{}/event-counts",
            &[("symbol", symbol)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get daily news event counts for the whole market: every news headline of the day, each
    /// counted once, with `data.entity` set to `"market"`. Same window options, response and
    /// free preview as [`event_counts`](Self::event_counts).
    ///
    /// `GET /api/v2/metrics/market/event-counts`
    ///
    /// - `options`: `days` (1 to 90, default 30), or `from` and `to` as `"YYYY-MM-DD"`.
    pub async fn market_event_counts(
        self,
        options: impl Into<Option<NewsSignalsOptions>>,
    ) -> Result<PreviewResponse<Option<EventCounts>>> {
        let options: Option<NewsSignalsOptions> = options.into();
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client
            .get("/api/v2/metrics/market/event-counts", qs.pairs())
            .await
    }

    /// Get daily headline score counts for a stock or entity.
    ///
    /// Per closed US Eastern day: how many of the entity's news headlines our decision models
    /// scored, how many scored strongly on each score (`UNCERTAINTY`, `PROMOTION`,
    /// `RESOLUTION`), and the count at each level. `data.scores` defines each score:
    /// `strong_from` on the 0 to 100 scale and its levels. `strong_headlines` counts a headline
    /// once however many of its scores were strong.
    ///
    /// Fails with [`Error::InvalidRequest`](crate::Error::InvalidRequest) before any request when
    /// `symbol` is empty, whitespace only, `"."` or `".."`.
    ///
    /// `GET /api/v2/metrics/entity/{entityId}/headline-scores`
    ///
    /// - `symbol`: Ticker symbol (e.g. "AAPL") or entity urlSlug (e.g. "Jensen-Huang").
    /// - `options`: `days` (1 to 90, default 30), or `from` and `to` as `"YYYY-MM-DD"`.
    pub async fn headline_scores(
        self,
        symbol: &str,
        options: impl Into<Option<NewsSignalsOptions>>,
    ) -> Result<PreviewResponse<Option<HeadlineScores>>> {
        let options: Option<NewsSignalsOptions> = options.into();
        let path = path(
            "/api/v2/metrics/entity/{}/headline-scores",
            &[("symbol", symbol)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get daily headline score counts for the whole market: every news headline of the day,
    /// each counted once, with `data.entity` set to `"market"`. Same window options, response
    /// and free preview as [`headline_scores`](Self::headline_scores).
    ///
    /// `GET /api/v2/metrics/market/headline-scores`
    ///
    /// - `options`: `days` (1 to 90, default 30), or `from` and `to` as `"YYYY-MM-DD"`.
    pub async fn market_headline_scores(
        self,
        options: impl Into<Option<NewsSignalsOptions>>,
    ) -> Result<PreviewResponse<Option<HeadlineScores>>> {
        let options: Option<NewsSignalsOptions> = options.into();
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client
            .get("/api/v2/metrics/market/headline-scores", qs.pairs())
            .await
    }
}
