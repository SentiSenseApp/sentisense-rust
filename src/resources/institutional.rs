//! `client.institutional()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.institutional()`. API docs: <https://sentisense.ai/docs/api/institutional-flows/>
#[derive(Debug, Clone, Copy)]
pub struct Institutional<'a> {
    client: &'a Client,
}

impl<'a> Institutional<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get available 13F reporting quarters, newest first.
    ///
    /// The first entry is usually the quarter that is still filing, so pick by the flag rather
    /// than by position: the first row whose `pending` is false. Each row also carries
    /// `ownershipEligible` and `ownershipEligibleAt`.
    ///
    /// `GET /api/v1/institutional/quarters`
    pub async fn quarters(self) -> Result<Vec<Quarter>> {
        let path = "/api/v1/institutional/quarters";
        let qs = Query::new();
        self.client.get_list(path, qs.pairs()).await
    }

    /// Get aggregate institutional activity per ticker for a quarter.
    ///
    /// `reportDate` is optional: omit it to get the latest available quarter, which may be
    /// a still-open one holding only early filers. The response then carries `reportDate`
    /// plus `isPending` and filer coverage counts so a partial quarter is clearly labeled.
    ///
    /// Returns the preview envelope, so the flows are one level down:
    /// `result.data.map(|d| d.inflows)`.
    ///
    /// `GET /api/v1/institutional/flows`
    pub async fn flows(
        self,
        report_date: Option<&str>,
        options: impl Into<Option<GetFlowsOptions>>,
    ) -> Result<PreviewResponse<Option<InstitutionalFlows>>> {
        let options: Option<GetFlowsOptions> = options.into();
        let path = "/api/v1/institutional/flows";
        let mut qs = Query::new();
        qs.push_opt("reportDate", report_date);
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get institutional holders for a specific stock.
    ///
    /// `reportDate` is optional: omit it (or pass `None` ahead of `options`) and the
    /// request carries no date, so the server serves this ticker's latest settled quarter,
    /// echoes it in `data.reportDate` with `data.selection.mode` set to `DEFAULT`, and reports
    /// any newer still-filing quarter separately in `data.earlyFilers`.
    ///
    /// Returns the preview envelope wrapping a `TickerHolders` object, so the rows
    /// are two levels down: `response.data.map(|d| d.holders)`, alongside ticker-level
    /// totals like `holderCount`. Free callers get a truncated `holders` array with
    /// `isPreview: true`.
    ///
    /// A widely held ticker returns thousands of rows: a megacap quarter is about
    /// 6,000 holders and 1.5 MB. Pass `limit` unless you really want all of them.
    /// Omitting `options` sends the original unbounded request.
    ///
    /// `limit` is the switch for the whole option set. With it, the response also carries
    /// `returnedCount`, `offset`, and a `notableChanges` summary, so you can walk the list
    /// without re-counting it. Without it, `offset` / `sortBy` / `sortDir` are ignored by the
    /// server and you get the full unsorted list back with a 200.
    ///
    /// The payload also says how its quarter was chosen (`selection`), reports a newer
    /// still-filing quarter separately (`earlyFilersStatus`, `earlyFilers`), lists well-known
    /// institutions matched against the full roster (`notableHolders`), and summarizes the
    /// quarter-over-quarter comparison (`comparisonReportDate`, `comparisonStatus`). Each
    /// holder row has its own `comparisonStatus`; only `AVAILABLE` on that row supports its
    /// change figures.
    ///
    /// Beside `data`, the envelope says how your ticker was resolved: `requestedTicker`,
    /// `resolution` (`share_class` when, for example, `GOOG` is answered with Alphabet's Class C
    /// roster rather than `GOOGL`'s) and `storedTicker`. See `HoldersResponse`.
    ///
    /// `GET /api/v1/institutional/holders/{ticker}`
    pub async fn holders(
        self,
        ticker: &str,
        report_date: Option<&str>,
        options: impl Into<Option<GetHoldersOptions>>,
    ) -> Result<HoldersResponse> {
        let options: Option<GetHoldersOptions> = options.into();
        let path = path("/api/v1/institutional/holders/{}", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_opt("reportDate", report_date);
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get a stock's institutional ownership quarter by quarter, newest first.
    ///
    /// Returns the preview envelope wrapping a `HoldersHistory` object, so the rows are
    /// two levels down: `response.data.map(|d| d.quarters)`. Each row carries the
    /// holder count, the share of the class institutions held (`institutionalOwnershipPct`),
    /// and the quarter's net shares bought or sold, dollar flow and position counts.
    ///
    /// The newest quarter can still be filing (`status: "filing"`), in which case its figures
    /// cover only the institutions that have filed so far. Quarters in which the security had
    /// no holdings are omitted.
    ///
    /// Free keys receive the newest four quarters with `isPreview: true` and `totalCount`
    /// holding the number of quarters in the full window. PRO receives the whole window
    /// without `totalCount`.
    ///
    /// Share classes are answered separately (`GOOG` and `GOOGL`, `BRK.A` and `BRK.B`).
    ///
    /// `GET /api/v1/institutional/holders/{ticker}/history`
    pub async fn holders_history(
        self,
        ticker: &str,
        options: impl Into<Option<GetHoldersHistoryOptions>>,
    ) -> Result<PreviewResponse<Option<HoldersHistory>>> {
        let options: Option<GetHoldersHistoryOptions> = options.into();
        let path = path(
            "/api/v1/institutional/holders/{}/history",
            &[("ticker", ticker)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get activist investor positions (NEW or INCREASED).
    ///
    /// Returns the preview envelope, so read the rows as `.data`.
    ///
    /// `GET /api/v1/institutional/activist`
    pub async fn activists(
        self,
        report_date: &str,
    ) -> Result<PreviewResponse<Vec<ActivistPosition>>> {
        let path = "/api/v1/institutional/activist";
        let mut qs = Query::new();
        qs.push("reportDate", report_date);
        self.client.get(path, qs.pairs()).await
    }

    /// Get convertible bond positions from 13F filings for one quarter, one row per issuer,
    /// grouped by the issuer's equity ticker.
    ///
    /// `reportDate` is the quarter end as an ISO date (e.g. `"2026-06-30"`); the API requires it,
    /// so take one from `quarters()`. Returns the preview envelope, so the rows are `.data`.
    ///
    /// The list holds at most 50 rows: the issuers with the largest `totalValue`, largest first,
    /// with no paging, so a quarter with more issuers stops at 50 and one with fewer returns fewer.
    /// A PRO key receives the whole list, up to 50 rows. A FREE key receives the top three with
    /// `isPreview: true` and `totalCount` holding the length of that capped list, so `totalCount`
    /// never exceeds 50.
    ///
    /// Each row's `bondTickers` is one comma-separated string, not an array.
    ///
    /// `GET /api/v1/institutional/bonds`
    pub async fn bond_flows(
        self,
        report_date: &str,
    ) -> Result<PreviewResponse<Vec<InstitutionalBondFlow>>> {
        let path = "/api/v1/institutional/bonds";
        let mut qs = Query::new();
        qs.push("reportDate", report_date);
        self.client.get(path, qs.pairs()).await
    }

    /// Get the call and put positions institutions reported on Form 13F for one quarter, one row
    /// per stock.
    ///
    /// These are quarter-end 13F holdings, not options market activity: for options volume, open
    /// interest and implied volatility, use `client.options` and `stocks().options_summary()`.
    ///
    /// `reportDate` is the quarter end as an ISO date (e.g. `"2026-06-30"`); the API requires it,
    /// so take one from `quarters()`. Returns the preview envelope, so the rows are `.data`.
    ///
    /// The list holds at most 50 rows: the stocks with the largest combined call and put value
    /// (`callValue` plus `putValue`), largest first, with no paging, so a quarter with more stocks
    /// stops at 50 and one with fewer returns fewer. A PRO key receives the whole list, up to 50
    /// rows. A FREE key receives the top three with `isPreview: true` and `totalCount` holding the
    /// length of that capped list, so `totalCount` never exceeds 50.
    ///
    /// `GET /api/v1/institutional/options`
    pub async fn option_flows(
        self,
        report_date: &str,
    ) -> Result<PreviewResponse<Vec<InstitutionalOptionFlow>>> {
        let path = "/api/v1/institutional/options";
        let mut qs = Query::new();
        qs.push("reportDate", report_date);
        self.client.get(path, qs.pairs()).await
    }

    /// Discover institutions: a paginated, AUM-ranked list of filers (slug + metadata)
    /// so you can find what to query without knowing slugs upfront.
    ///
    /// Each institution is rolled up by parent filer, so a multi-filer manager
    /// (e.g. Vanguard) appears once with combined AUM. Summary only; use
    /// `institution_detail` for a filer's full holdings.
    ///
    /// Requires an API key but does not consume monthly quota (per-minute rate
    /// limits still apply). Returns the unwrapped list payload.
    ///
    /// `GET /api/v1/institutional/institutions`
    pub async fn list_institutions(
        self,
        options: impl Into<Option<ListInstitutionsOptions>>,
    ) -> Result<Option<InstitutionList>> {
        let options: Option<ListInstitutionsOptions> = options.into();
        let path = "/api/v1/institutional/institutions";
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        let response: InstitutionListResponse = self.client.get(path, qs.pairs()).await?;
        Ok(response.data)
    }

    /// Get the full profile, summary stats, and current-quarter holdings for a
    /// specific institutional filer.
    ///
    /// Resolved by URL slug (e.g. `Berkshire-Hathaway`) or numeric SEC CIK.
    /// Free users receive the profile and top 10 holdings; PRO users receive the
    /// full holdings array. Returns 404 if the slug or CIK is unknown.
    ///
    /// Returns the preview envelope wrapping an `InstitutionDetail`. `data.positions_held` is
    /// the full portfolio count excluding `SOLD_OUT` rows, even on a truncated holdings list.
    ///
    /// When the filing compares with the preceding quarter (`comparisonStatus` is `AVAILABLE`),
    /// the payload also carries `priorTotalValueUsd` and `priorPositionsHeld`, and each holding
    /// carries `priorValueUsd`, `priorPortfolioWeight` and `estimatedFlowUsd` (an estimate from
    /// two quarter-end snapshots, not a reported trade). Each is absent when it does not apply.
    ///
    /// `options.limit` returns a sorted page of holdings and adds `returnedCount` and `offset` to
    /// `data` and `totalCount` to the envelope; `sortBy`, `sortDir`, `changeType`, `q` and
    /// `minWeight` only take effect together with it (PRO only). `changeType` also accepts `"HELD"`,
    /// every position still held whatever its change; values combine as a union. With a filter set, `data.matchTotals`
    /// sums every matching holding, not just the page. Calling with `None` sends no options.
    ///
    /// `GET /api/v1/institutional/institution/{slugOrCik}`
    pub async fn institution_detail(
        self,
        slug_or_cik: &str,
        options: impl Into<Option<GetInstitutionDetailOptions>>,
    ) -> Result<PreviewResponse<Option<InstitutionDetail>>> {
        let options: Option<GetInstitutionDetailOptions> = options.into();
        let path = path(
            "/api/v1/institutional/institution/{}",
            &[("slugOrCik", slug_or_cik)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get an institution's 13F book filing by filing, newest first.
    ///
    /// Returns the preview envelope wrapping an `InstitutionHistory`, so the rows are two
    /// levels down: `response.data.map(|d| d.quarters)`. Each row carries the
    /// filing's reported value, positions held and top-10 concentration, and, when it compares
    /// with the quarter before (`comparisonStatus: "AVAILABLE"`), the position counts and the
    /// estimated dollars bought, trimmed and exited. Those comparison fields are absent
    /// otherwise, never zero. The flows are estimates from two quarter-end snapshots, not
    /// reported cash flow. A 13F covers long US-listed equity only.
    ///
    /// Pass `tickers` to also get `data.positions`: each ticker maps to its shares and value per
    /// filing, newest first. A filing in which the institution did not hold the ticker is absent
    /// from its list. Free keys receive positions only for the institution's ten largest
    /// holdings; other tickers are left out.
    ///
    /// Free keys receive the newest four filings with `isPreview: true` and `totalCount` holding
    /// the number of filings in the requested window. The first request for a large multi-filer
    /// institution can take a few seconds; when too many such computations run at once the API
    /// answers 503 with a `Retry-After` header.
    ///
    /// `GET /api/v1/institutional/institution/{slugOrCik}/history`
    pub async fn institution_history(
        self,
        slug_or_cik: &str,
        options: impl Into<Option<GetInstitutionHistoryOptions>>,
    ) -> Result<PreviewResponse<Option<InstitutionHistory>>> {
        let options: Option<GetInstitutionHistoryOptions> = options.into();
        let path = path(
            "/api/v1/institutional/institution/{}/history",
            &[("slugOrCik", slug_or_cik)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }
}
