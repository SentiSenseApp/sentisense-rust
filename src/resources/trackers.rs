//! `client.trackers()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Trackers: observational data products published as a standardized
/// `TrackerSnapshot` envelope. Every tracker (institution rankings,
/// hedge-fund reported returns, social trackers, market monitoring dashboards)
/// returns the same shape, so consumers write one renderer per `viewType` and
/// get every current and future SentiSense tracker for free.
///
/// See TrackerSnapshot.
///
/// Reached with `client.trackers()`. API docs: <https://sentisense.ai/docs/api/trackers/>
#[derive(Debug, Clone, Copy)]
pub struct Trackers<'a> {
    client: &'a Client,
}

impl<'a> Trackers<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List every publicly-visible tracker: id, display name, category,
    /// one-line description, and the methodology anchor to link out to.
    ///
    /// `GET /api/v1/trackers`
    pub async fn list(self) -> Result<TrackerListResponse> {
        let path = "/api/v1/trackers";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }

    /// Consumer Pulse: the `trending-products` tracker ranks trending products
    /// by mention volume and weekly growth. For unusual changes in attention
    /// across sources, including declines, use `client.pulse().trending(None)`.
    /// Product attention is a signal for public companies and does not
    /// recommend purchases.
    ///
    /// This call returns a standardized snapshot envelope for any tracker.
    ///
    /// Returns the envelope as-is: `{ isPreview, previewReason, totalCount?, data }`.
    /// When `data.viewType === "table"` the rows live at `data.rows[]`; when
    /// `"choropleth"` they live at `data.geo[]`; etc. Dispatch on `viewType`
    /// in your renderer.
    ///
    /// `GET /api/v1/trackers/{trackerId}`
    ///
    /// - `tracker_id`: slug from `list`, e.g. `"institution-concentration"`.
    /// - `params`: provider-specific query params, e.g. `TrackerGetParams::new().scope("nasdaq100")` for `market-heatmap`, or `TrackerGetParams::new().filter([("state", "TX")])` for a tracker that lists `filters`. A bad `filter` fails with `Error::Api` with `code: "invalid_filter"`.
    pub async fn get(
        self,
        tracker_id: &str,
        options: impl Into<Option<TrackerGetParams>>,
    ) -> Result<TrackerSnapshotResponse> {
        let options: Option<TrackerGetParams> = options.into();
        let path = path("/api/v1/trackers/{}", &[("trackerId", tracker_id)])?;
        let mut qs = Query::new();
        if let Some(params) = options.as_ref() {
            for (k, v) in params.to_query() {
                qs.push(&k, v);
            }
        }
        self.client.get(&path, qs.pairs()).await
    }
}
