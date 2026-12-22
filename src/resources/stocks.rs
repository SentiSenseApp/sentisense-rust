//! `client.stocks()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.stocks()`. API docs: <https://sentisense.ai/docs/api/stocks/>
#[derive(Debug, Clone, Copy)]
pub struct Stocks<'a> {
    client: &'a Client,
}

impl<'a> Stocks<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List all available ticker symbols.
    ///
    /// `GET /api/v1/stocks`
    pub async fn list(self) -> Result<Vec<String>> {
        let path = "/api/v1/stocks";
        let qs = Query::new();
        self.client.get_list(path, qs.pairs()).await
    }

    /// List all stocks with company names, kbEntityId, urlSlug.
    ///
    /// `GET /api/v1/stocks/detailed`
    pub async fn list_detailed(self) -> Result<Vec<StockDetail>> {
        let path = "/api/v1/stocks/detailed";
        let qs = Query::new();
        let rows: Vec<StockDetail> = self.client.get_list(path, qs.pairs()).await?;
        Ok(with_legacy_name(rows))
    }

    /// Get popular ticker symbols.
    ///
    /// `GET /api/v1/stocks/popular`
    pub async fn list_popular(self) -> Result<Vec<String>> {
        let path = "/api/v1/stocks/popular";
        let qs = Query::new();
        self.client.get_list(path, qs.pairs()).await
    }

    /// Get popular stocks with details.
    ///
    /// `GET /api/v1/stocks/popular/detailed`
    pub async fn list_popular_detailed(self) -> Result<Vec<StockDetail>> {
        let path = "/api/v1/stocks/popular/detailed";
        let qs = Query::new();
        let rows: Vec<StockDetail> = self.client.get_list(path, qs.pairs()).await?;
        Ok(with_legacy_name(rows))
    }

    /// Get real-time price for a single ticker.
    ///
    /// `GET /api/v1/stocks/price`
    pub async fn price(self, ticker: &str) -> Result<StockPrice> {
        let path = "/api/v1/stocks/price";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        self.client.get(path, qs.pairs()).await
    }

    /// Get aggregate quote snapshot: live price, today OHLC, 52-week range,
    /// market cap, P/E, EPS TTM, and dividend yield in a single call.
    /// All fields except `ticker` may be null when upstream data is unavailable.
    ///
    /// A fund ticker gets a normal quote without AUM or NAV, plus `seeInstead` pointing at the
    /// fund quote when that covers it: call `etfs().quote()` for those fields.
    ///
    /// `GET /api/v1/stocks/{ticker}/quote`
    pub async fn quote(self, ticker: &str) -> Result<StockQuote> {
        let path = path("/api/v1/stocks/{}/quote", &[("ticker", ticker)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Compare the Risk Factors text of a company's SEC filings, each with the one before it.
    ///
    /// Every row sets one 10-K or 10-Q against the previous filing of the same form, newest
    /// first: how much the section changed, and excerpts of the passages added, removed or
    /// rewritten. `diff` is `None` on a free preview and on the earliest filing held for a
    /// form. A ticker outside coverage returns an empty `data`, not an error.
    ///
    /// `GET /api/v1/stocks/{ticker}/what-changed`
    pub async fn what_changed(
        self,
        ticker: &str,
        options: impl Into<Option<WhatChangedOptions>>,
    ) -> Result<WhatChanged> {
        let path = path("/api/v1/stocks/{}/what-changed", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(options.into().as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get real-time prices for multiple tickers.
    ///
    /// `GET /api/v1/stocks/prices`
    pub async fn prices<S: AsRef<str>>(self, tickers: &[S]) -> Result<Vec<StockPrice>> {
        let path = "/api/v1/stocks/prices";
        let mut qs = Query::new();
        qs.push_list("tickers", tickers);
        self.client.get_list(path, qs.pairs()).await
    }

    /// Get batch company logo URLs.
    ///
    /// `GET /api/v1/stocks/images`
    pub async fn images<S: AsRef<str>>(
        self,
        tickers: &[S],
        options: impl Into<Option<GetImagesOptions>>,
    ) -> Result<std::collections::HashMap<String, StockImage>> {
        let options: Option<GetImagesOptions> = options.into();
        let path = "/api/v1/stocks/images";
        let mut qs = Query::new();
        qs.push_list("tickers", tickers);
        qs.push_options(options.as_ref())?;
        self.client
            .get::<crate::de::ResponseMap<StockImage>>(path, qs.pairs())
            .await
            .map(|map| map.0)
    }

    /// Get company profiles with branding, market cap, sector.
    ///
    /// `GET /api/v1/stocks/descriptions`
    pub async fn descriptions<S: AsRef<str>>(
        self,
        tickers: &[S],
        options: impl Into<Option<GetDescriptionsOptions>>,
    ) -> Result<std::collections::HashMap<String, StockProfile>> {
        let options: Option<GetDescriptionsOptions> = options.into();
        let path = "/api/v1/stocks/descriptions";
        let mut qs = Query::new();
        qs.push_list("tickers", tickers);
        qs.push_options(options.as_ref())?;
        self.client
            .get::<crate::de::ResponseMap<StockProfile>>(path, qs.pairs())
            .await
            .map(|map| map.0)
    }

    /// Get peer/similar stocks.
    ///
    /// `GET /api/v1/stocks/{ticker}/similar`
    pub async fn similar(
        self,
        ticker: &str,
        options: impl Into<Option<GetSimilarOptions>>,
    ) -> Result<Vec<SimilarStock>> {
        let options: Option<GetSimilarOptions> = options.into();
        let path = path("/api/v1/stocks/{}/similar", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get_list(&path, qs.pairs()).await
    }

    /// List the ETFs that hold a stock, heaviest weight first.
    ///
    /// Returns a bare array (no preview envelope) on every tier, sorted by `weightPct`
    /// descending, then `etfTicker` ascending. A ticker no tracked fund holds, or an unknown
    /// ticker, returns an empty list rather than failing. Only funds SentiSense tracks with a
    /// holdings file are searched, and some funds' holdings are partial, so the list is not
    /// every fund in the market. `ticker` is case-insensitive. Counts against the monthly
    /// quota like other data endpoints.
    ///
    /// `GET /api/v1/stocks/{ticker}/etfs`
    pub async fn etfs(
        self,
        ticker: &str,
        options: impl Into<Option<GetStockEtfsOptions>>,
    ) -> Result<Vec<EtfMembership>> {
        let options: Option<GetStockEtfsOptions> = options.into();
        let path = path("/api/v1/stocks/{}/etfs", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get_list(&path, qs.pairs()).await
    }

    /// Get company profile (CEO, sector, industry, market data).
    ///
    /// `GET /api/v1/stocks/{ticker}/profile`
    pub async fn profile(
        self,
        ticker: &str,
        options: impl Into<Option<GetProfileOptions>>,
    ) -> Result<StockProfile> {
        let options: Option<GetProfileOptions> = options.into();
        let path = path("/api/v1/stocks/{}/profile", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get the headline sentiment picture for a stock in one call.
    ///
    /// Returns the SentiSense Score with its 30-day regime, mention volume and social
    /// dominance, per-source tone in `bySource`, plus related tickers, story drivers, a
    /// narrative and an FAQ. Available in full on every API-key tier.
    ///
    /// Use `entity_metrics().metrics(ticker, "sentiment", ...)` instead when you need a time
    /// series over a specific window rather than the headline read. Returns 404 for tickers
    /// with no sentiment coverage.
    ///
    /// `GET /api/v1/stocks/{ticker}/sentiment`
    pub async fn sentiment(self, ticker: &str) -> Result<PreviewResponse<Option<StockSentiment>>> {
        let path = path("/api/v1/stocks/{}/sentiment", &[("ticker", ticker)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Get related entities (people, products, partners).
    ///
    /// `GET /api/v1/stocks/{ticker}/entities`
    pub async fn entities(self, ticker: &str) -> Result<Vec<StockEntity>> {
        let path = path("/api/v1/stocks/{}/entities", &[("ticker", ticker)])?;
        let qs = Query::new();
        self.client.get_list(&path, qs.pairs()).await
    }

    /// Get the company knowledge graph around a stock: the people, products, peers and other
    /// entities linked to the company, and the typed relationships between them.
    ///
    /// Every identifier in the response is a slug, the same handle the metric and document
    /// endpoints take, so a node can be passed straight to them. `depth` is 1 (default) or 2,
    /// `cap` limits the number of non-root nodes (1 to 200, default 75); the root is always
    /// included in addition. Out-of-range values are rejected with a 400. A ticker with no
    /// graph returns a `Error::NotFound`.
    ///
    /// `GET /api/v1/stocks/{ticker}/graph`
    pub async fn graph(
        self,
        ticker: &str,
        options: impl Into<Option<GetStockGraphOptions>>,
    ) -> Result<StockGraph> {
        let options: Option<GetStockGraphOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/stocks/{}/graph", &[("ticker", &ticker_upper)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get AI-generated stock analysis report. Requires PRO tier.
    ///
    /// `depth: "deep"` returns the full curated report and consumes one report view on
    /// metered tiers; the default `"basic"` returns the one-paragraph summary.
    ///
    /// `GET /api/v1/stocks/{ticker}/ai-summary`
    pub async fn ai_summary(
        self,
        ticker: &str,
        options: impl Into<Option<GetAISummaryOptions>>,
    ) -> Result<AISummary> {
        let options: Option<GetAISummaryOptions> = options.into();
        let path = path("/api/v1/stocks/{}/ai-summary", &[("ticker", ticker)])?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get sentiment/mention metrics breakdown by entity, over a window with a start and an end.
    ///
    /// `GET /api/v1/stocks/{ticker}/metrics/{metricType}/breakdown`
    pub async fn metrics_breakdown(
        self,
        ticker: &str,
        metric_type: &str,
        options: impl Into<Option<GetMetricsBreakdownOptions>>,
    ) -> Result<MetricsBreakdown> {
        let options: Option<GetMetricsBreakdownOptions> = options.into();
        let path = path(
            "/api/v1/stocks/{}/metrics/{}/breakdown",
            &[("ticker", ticker), ("metricType", metric_type)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get historical OHLCV chart data.
    ///
    /// The API returns a bare array of points; this normalizes it to
    /// `{ ticker, timeframe, data }`. `timeframe` echoes the requested value
    /// (defaulting to "1M", matching the server default when omitted).
    ///
    /// `GET /api/v1/stocks/chart`
    pub async fn chart(
        self,
        ticker: &str,
        options: impl Into<Option<GetChartOptions>>,
    ) -> Result<ChartData> {
        let options: Option<GetChartOptions> = options.into();
        let path = "/api/v1/stocks/chart";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        qs.push_options(options.as_ref())?;
        let timeframe = options
            .as_ref()
            .and_then(|o| o.timeframe.clone())
            .unwrap_or_else(|| "1M".to_owned());
        let data: Vec<ChartDataPoint> = self.client.get_list(path, qs.pairs()).await?;
        Ok(ChartData::normalized(ticker, timeframe, data))
    }

    /// Get current market open/closed/pre-market/after-hours status.
    ///
    /// `GET /api/v1/stocks/market-status`
    pub async fn market_status(self) -> Result<MarketStatus> {
        let path = "/api/v1/stocks/market-status";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }

    /// Get financial statement data for one reporting period: income statement, balance sheet,
    /// and cash flow, including `capitalExpenditure` and `freeCashFlow`.
    ///
    /// Capital expenditure is signed as filed, so normally negative. See `Fundamentals`
    /// for the free-cash-flow relationship and when it is `None`.
    ///
    /// `GET /api/v1/stocks/fundamentals`
    pub async fn fundamentals(
        self,
        ticker: &str,
        options: impl Into<Option<GetFundamentalsOptions>>,
    ) -> Result<Fundamentals> {
        let options: Option<GetFundamentalsOptions> = options.into();
        let path = "/api/v1/stocks/fundamentals";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get up to 40 quarters or 20 years of full financial statements, newest first: the same
    /// period object as `fundamentals()`, with the trailing-twelve-month, price-ratio and market
    /// fields null on every row. A ticker with no statements returns an empty `periods` and a
    /// `reason` rather than failing.
    ///
    /// Periods served from an SEC-backed record carry the optional provenance fields `source`,
    /// `sourceRef`, `secFiled` and `lineSources`; see `Fundamentals`.
    ///
    /// `GET /api/v1/stocks/fundamentals/history`
    pub async fn fundamentals_history(
        self,
        ticker: &str,
        options: impl Into<Option<GetFundamentalsHistoryOptions>>,
    ) -> Result<FundamentalsHistory> {
        let options: Option<GetFundamentalsHistoryOptions> = options.into();
        let path = "/api/v1/stocks/fundamentals/history";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get available fiscal periods. The periods are in `periods`.
    ///
    /// `GET /api/v1/stocks/fundamentals/periods`
    pub async fn fundamentals_periods(self, ticker: &str) -> Result<FundamentalsPeriodsResponse> {
        let path = "/api/v1/stocks/fundamentals/periods";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        self.client.get(path, qs.pairs()).await
    }

    /// Get price-to-earnings for one stock: the trailing and forward P/E at the latest price
    /// and the trailing P/E over time. Omitted options serve quarterly points over 5 years. A
    /// ticker with no statements resolves with an `unavailable_reason` on each block and no
    /// points, not an error.
    ///
    /// Setting `range` together with `from` or `to` returns
    /// [`Error::InvalidRequest`](crate::Error::InvalidRequest) without sending a request.
    ///
    /// `GET /api/v1/stocks/fundamentals/pe`
    pub async fn fundamentals_pe(
        self,
        ticker: &str,
        options: impl Into<Option<GetFundamentalsPeOptions>>,
    ) -> Result<FundamentalsPe> {
        let options: Option<GetFundamentalsPeOptions> = options.into();
        if let Some(o) = &options {
            if o.range.is_some() && (o.from.is_some() || o.to.is_some()) {
                return Err(crate::Error::InvalidRequest(
                    "fundamentals_pe takes either range or from/to, not both".to_owned(),
                ));
            }
        }
        let path = "/api/v1/stocks/fundamentals/pe";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get the trailing-twelve-month fundamentals snapshot: TTM ratios, a different
    /// shape from the per-period statement data `fundamentals()` returns.
    ///
    /// `GET /api/v1/stocks/fundamentals/current`
    pub async fn current_fundamentals(self, ticker: &str) -> Result<TtmFundamentals> {
        let path = "/api/v1/stocks/fundamentals/current";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        self.client.get(path, qs.pairs()).await
    }

    /// Get the income-statement series per fiscal period (revenue, gross profit, operating
    /// income, net income and EPS), recent periods only. For longer history use
    /// `fundamentals_history()`.
    ///
    /// `GET /api/v1/stocks/fundamentals/historical/revenue`
    pub async fn historical_revenue(self, ticker: &str) -> Result<HistoricalRevenue> {
        let path = "/api/v1/stocks/fundamentals/historical/revenue";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        self.client.get(path, qs.pairs()).await
    }

    /// Get short interest history (FINRA), newest first: shares short, days to cover and
    /// average daily volume per settlement date. `limit` defaults to 24 settlement dates.
    ///
    /// `GET /api/v1/stocks/short-interest`
    pub async fn short_interest(
        self,
        ticker: &str,
        options: impl Into<Option<GetShortInterestOptions>>,
    ) -> Result<ShortInterest> {
        let options: Option<GetShortInterestOptions> = options.into();
        let path = "/api/v1/stocks/short-interest";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get float information.
    ///
    /// `GET /api/v1/stocks/float`
    pub async fn float(self, ticker: &str) -> Result<FloatInfo> {
        let path = "/api/v1/stocks/float";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        self.client.get(path, qs.pairs()).await
    }

    /// Get daily short volume, newest first: shares sold short against total volume on the
    /// reporting venues. `limit` defaults to 90 trading days.
    ///
    /// `GET /api/v1/stocks/short-volume`
    pub async fn short_volume(
        self,
        ticker: &str,
        options: impl Into<Option<GetShortVolumeOptions>>,
    ) -> Result<ShortVolume> {
        let options: Option<GetShortVolumeOptions> = options.into();
        let path = "/api/v1/stocks/short-volume";
        let mut qs = Query::new();
        qs.push("ticker", ticker);
        qs.push_options(options.as_ref())?;
        self.client.get(path, qs.pairs()).await
    }

    /// Get company-specific KPI time-series for a ticker. Returns curated GAAP and
    /// non-GAAP metrics from earnings filings (e.g. iPhone unit sales, Tesla deliveries,
    /// AWS revenue).
    ///
    /// A preview with hidden series has `kpis: None`. A visible list can be empty.
    /// Returns 404 for tickers that do not yet have curated coverage.
    ///
    /// Coverage today: near-complete for the S&P 500 plus extended universe
    /// (900+ tickers). Use `list_kpi_coverage()` to enumerate.
    ///
    /// `GET /api/v1/stocks/{ticker}/kpis`
    pub async fn kpis(self, ticker: &str) -> Result<PreviewResponse<Option<CompanyKpisData>>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/stocks/{}/kpis", &[("ticker", &ticker_upper)])?;
        let qs = Query::new();
        let mut response: PreviewResponse<Option<CompanyKpisData>> =
            self.client.get(&path, qs.pairs()).await?;
        // Older previews used an empty array for the hidden series.
        if response.is_withheld("data.kpis") || response.is_preview {
            if let Some(data) = &mut response.data {
                if data.kpis.as_ref().is_some_and(Vec::is_empty) {
                    data.kpis = None;
                }
            }
        }
        Ok(response)
    }

    /// List every ticker with curated KPI coverage. Returns `{count, tickers: [...]}`
    /// with lightweight metadata (ticker, companyName, lastUpdated, kpiCount).
    /// Sorted alphabetically by ticker.
    ///
    /// Auth: API key required, but the call does NOT consume your monthly quota
    /// (rate-limit-per-minute still applies).
    ///
    /// `GET /api/v1/stocks/with-kpis`
    pub async fn list_kpi_coverage(self) -> Result<KpiCoverageResponse> {
        let path = "/api/v1/stocks/with-kpis";
        let qs = Query::new();
        self.client.get(path, qs.pairs()).await
    }

    /// List the KPI metadata tuples available for a ticker (`id, name, category,
    /// chartType`) without paying the cost of the full series payload. Mirrors
    /// the `/api/v1/insights/stock/{ticker}/types` precedent.
    ///
    /// Auth: API key required, no quota cost. 404 if the ticker has no curated KPIs.
    ///
    /// `GET /api/v1/stocks/{ticker}/kpis/types`
    pub async fn kpi_types(self, ticker: &str) -> Result<Vec<KpiTypeEntry>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/stocks/{}/kpis/types", &[("ticker", &ticker_upper)])?;
        let qs = Query::new();
        self.client.get_list(&path, qs.pairs()).await
    }

    /// Get the end-of-day options dossier for one stock or ETF: the session's aggregate, its
    /// percentile context, the open-interest wall structure with max pain, and the contracts
    /// whose volume ran far ahead of their open interest.
    ///
    /// End of day, not live. `asOf` is the prior trading session and the data refreshes the
    /// following morning, so this is positioning, not a quote feed.
    ///
    /// **`data` is `None` for a ticker outside the covered universe**, which is the most
    /// actively optioned US names plus the tracked ETFs, and for a covered ticker with no
    /// snapshot yet. An unknown symbol behaves the same way rather than answering 404, so treat
    /// a null as "no coverage", never as an error. A covered ticker still building its baseline
    /// returns its raw readings with the percentiles omitted.
    ///
    /// Percentiles compare a ticker to its own trailing history, never to another ticker, so an
    /// ETF's readings are not comparable with a single stock's.
    ///
    /// Tiering: a PRO key always receives the full dossier. A FREE key receives it for the first
    /// ten calls each calendar month and a headline-only preview after that, with `isPreview`
    /// true; calls that return a null `data` never spend that allowance. The headline preview has
    /// no nested objects: its readings arrive flat as `data.ivRank1y`, `data.atmIv`,
    /// `data.expectedMove1d`, `data.pcVol`, `data.pcVolPctl1y` and `data.maxPain`. On a FREE key
    /// the envelope's `dossierAllowance`, when available, says how many full dossiers are left
    /// this calendar month and when the count resets.
    ///
    /// `GET /api/v1/stocks/{ticker}/options/summary`
    pub async fn options_summary(
        self,
        ticker: &str,
    ) -> Result<PreviewResponse<Option<OptionsSummary>>> {
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/stocks/{}/options/summary",
            &[("ticker", &ticker_upper)],
        )?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }

    /// Get the daily options aggregates for one stock or ETF as a time series, oldest first.
    /// Use it to chart how a reading has trended: implied volatility, put/call flow, skew.
    ///
    /// Each element has the same shape as the dossier's `latest` aggregate, so a chart built
    /// off `options_summary` reads this series without a second mapping.
    ///
    /// **A null payload is not how this one reports no coverage.** Unlike
    /// `client.stocks().options_summary()`, an uncovered ticker, an unknown symbol and a covered
    /// ticker with nothing stored yet all answer with a populated object whose `series` is
    /// empty. Check the array's length, not the payload.
    ///
    /// The window served is not always the window requested: an unrecognised value clamps to
    /// `"1y"` rather than erroring, and a FREE key always receives `"1y"`. Read `data.window`
    /// for what you actually got. `"5y"` means all stored history, currently a little over two
    /// years, so it can answer with nearly the same series as `"2y"`.
    ///
    /// `GET /api/v1/stocks/{ticker}/options/history`
    pub async fn options_history(
        self,
        ticker: &str,
        options: impl Into<Option<GetOptionsHistoryOptions>>,
    ) -> Result<PreviewResponse<Option<OptionsHistory>>> {
        let options: Option<GetOptionsHistoryOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/stocks/{}/options/history",
            &[("ticker", &ticker_upper)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get one stock's or ETF's intraday options series for one session: its numbers at every
    /// 15-minute cycle of the intraday board, oldest cycle first.
    ///
    /// Use it to test an intraday signal against what the board actually showed at each point in
    /// the day, then compare it with the session's end-of-day row from
    /// `client.stocks().options_history()`. Each point carries call and put volume so far, the
    /// put/call ratio, the unusual-contract count, the percentile of the largest qualifying
    /// contract against the ticker's own year, and the ATM implied volatility. It never carries a
    /// contract symbol, strike, price, premium, open interest or print size.
    ///
    /// **PRO only.** A FREE key receives the standard preview: `isPreview` true, `previewReason`
    /// `"PRO_REQUIRED"`, an `upgrade` hint, and `data: null`.
    ///
    /// **No data is an empty `series`, not a null payload.** A weekend, a holiday, a session from
    /// before the history was kept, a ticker outside the board and an unknown symbol all answer
    /// with `data.series` empty. `data.missingCycles` lists cycles with no stored history (a cycle
    /// that published no board, or one whose history was lost), where the ticker's numbers are
    /// unknown rather than zero. `data.cycles` counts the session's stored cycles, so `series` can
    /// be shorter. A malformed or future `session` fails with
    /// an `Error::Api` (status 400, code `invalid_session`). A 503 means the stored series could
    /// not be read; it is retried like any other 503 and never answered with a partial series.
    ///
    /// `GET /api/v1/stocks/{ticker}/options/intraday-history`
    pub async fn options_intraday_history(
        self,
        ticker: &str,
        options: impl Into<Option<GetOptionsIntradayHistoryOptions>>,
    ) -> Result<PreviewResponse<Option<OptionsIntradayHistory>>> {
        let options: Option<GetOptionsIntradayHistoryOptions> = options.into();
        let ticker_upper = ticker.to_uppercase();
        let path = path(
            "/api/v1/stocks/{}/options/intraday-history",
            &[("ticker", &ticker_upper)],
        )?;
        let mut qs = Query::new();
        qs.push_options(options.as_ref())?;
        self.client.get(&path, qs.pairs()).await
    }

    /// Get the SentiSense Rating for one stock: where it ranks against the other stocks rated
    /// that day, and the six dimensions the rank is blended from.
    ///
    /// The Rating is a *relative*, automatically generated research signal, for informational
    /// and educational purposes only. It ranks a stock against its cross-section; it is not
    /// financial, investment or trading advice and it is not a recommendation about any
    /// security. `disclaimer` carries the wording to display alongside a grade. Methodology:
    /// <https://sentisense.ai/methodology/#sentisense-rating>
    ///
    /// **An enum on `rated`.** `StockRatingResponse::Rated` carries `score`, `letter`,
    /// `percentile`, `composite`, `ratedCount` and `methodologyVersion`;
    /// `StockRatingResponse::NotRated` carries `reason`, `dimensionsPresent` and
    /// `presentDimensions`. Match on the variant rather than testing a field for `None`.
    ///
    /// **Having no grade is a normal 200, not a 404.** ETFs and tickers outside the swept
    /// universe answer with `rated` false, and the composition still arrives so a card can
    /// render. Only a ticker that returns nothing we track fails with
    /// `Error::NotFound`; a request with no usable key fails with
    /// `Error::Authentication`.
    ///
    /// `dimensions` always holds all six rows in a fixed order, including the ones with no
    /// data, which arrive with `present` false and a `None` percentile. Read `present` first
    /// and never read a missing percentile as zero.
    ///
    /// **`score` and `percentile` are different numbers.** `percentile` is the rank of the
    /// blended signals against the day's rated set, and
    /// `score` is `percentile` minus the sum of every `riskAdjustments[].points`, floored at 10 when
    /// fewer than five dimensions are available and at 0 otherwise. `letter` is the band
    /// `score` falls in, at edges 90, 70, 30 and 10, while `bucketLetter` is the band the
    /// percentile alone would fall in, so a difference between the two letters is exactly
    /// what the conditions cost. `riskConditions` names the active ones, `riskAdjustments`
    /// gives the points each cost (graded, up to 12 apiece), and `penaltyPoints` is their
    /// sum. `letter` is served as stored, so read it instead of computing your own bucket
    /// edges. The five fields arrive from the next API deploy onward and are optional, so a
    /// response served before then still parses.
    ///
    /// For the daily history of a stock's score, ask `client.entity_metrics().metrics()` for
    /// the `sentisense_rating` metric.
    ///
    /// `GET /api/v1/rating/{ticker}`
    pub async fn rating(self, ticker: &str) -> Result<StockRatingResponse> {
        let ticker_upper = ticker.to_uppercase();
        let path = path("/api/v1/rating/{}", &[("ticker", &ticker_upper)])?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }
}
