//! `client.calendar()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.calendar()`. API docs: <https://sentisense.ai/docs/api/calendar/>
#[derive(Debug, Clone, Copy)]
pub struct Calendar<'a> {
    client: &'a Client,
}

impl<'a> Calendar<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List the calendars the API serves, with the path of each, so a client can find them
    /// without hardcoding paths.
    ///
    /// Every tier receives the same list, and the call does not count against the monthly quota;
    /// the per-minute rate limit still applies.
    ///
    /// `GET /api/v1/calendar`
    pub async fn list(self) -> Result<CalendarListResponse> {
        let path = "/api/v1/calendar";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }

    /// Upcoming company earnings, sorted by date.
    ///
    /// Key-required. A FREE key returns the current week (`isPreview: true`); a PRO
    /// key returns the full forward window (about 60 days). Field richness is
    /// identical across tiers: the gate is how far ahead you can see, not which
    /// columns you get. On a preview, `totalCount` is the full-window event count.
    ///
    /// `GET /api/v1/calendar/earnings`
    pub async fn earnings(
        self,
        options: impl Into<Option<GetEarningsCalendarOptions>>,
    ) -> Result<PreviewResponse<Option<EarningsCalendarResponse>>> {
        let options: Option<GetEarningsCalendarOptions> = options.into();
        let path = "/api/v1/calendar/earnings";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }
}
