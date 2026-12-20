//! Every method sends the request the API expects: method, path (with encoded and, where
//! the API wants it, upper-cased path values), query string and the defaults the client fills.
//!
//! These tests check requests only: every call is answered with `{}` and its result is
//! ignored. Decoding real response shapes is covered in `decode.rs`.

mod common;

use common::{client, path_of, query_of, FakeTransport};
use sentisense::types::*;

struct Expect<'a> {
    fake: &'a FakeTransport,
    checked: usize,
}

impl Expect<'_> {
    fn req(&mut self, method: &str, path: &str, query: &[(&str, &str)]) {
        assert_eq!(
            self.fake.count(),
            1,
            "expected exactly one request for {path}"
        );
        let req = self.fake.last();
        assert_eq!(req.method.as_str(), method, "{path}");
        assert_eq!(path_of(&req), path);
        let mut want: Vec<(String, String)> = query
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        want.sort();
        assert_eq!(query_of(&req), want, "query of {path}");
        self.fake.clear();
        self.checked += 1;
    }
}

#[tokio::test]
async fn every_method_sends_the_expected_request() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client(&fake);
    let mut e = Expect {
        fake: &fake,
        checked: 0,
    };

    // ── stocks (35) ──
    let s = c.stocks();
    let _ = s.list().await;
    e.req("GET", "/api/v1/stocks", &[]);
    let _ = s.list_detailed().await;
    e.req("GET", "/api/v1/stocks/detailed", &[]);
    let _ = s.list_popular().await;
    e.req("GET", "/api/v1/stocks/popular", &[]);
    let _ = s.list_popular_detailed().await;
    e.req("GET", "/api/v1/stocks/popular/detailed", &[]);
    let _ = s.price("AAPL").await;
    e.req("GET", "/api/v1/stocks/price", &[("ticker", "AAPL")]);
    let _ = s.quote("brk/b").await;
    e.req("GET", "/api/v1/stocks/brk%2Fb/quote", &[]);
    let _ = s.prices(&["AAPL", "MSFT"]).await;
    e.req("GET", "/api/v1/stocks/prices", &[("tickers", "AAPL,MSFT")]);
    let _ = s
        .images(&["AAPL", "TSLA"], GetImagesOptions::new().forced(true))
        .await;
    e.req(
        "GET",
        "/api/v1/stocks/images",
        &[("tickers", "AAPL,TSLA"), ("forced", "true")],
    );
    let _ = s.descriptions(&[String::from("AAPL")], None).await;
    e.req("GET", "/api/v1/stocks/descriptions", &[("tickers", "AAPL")]);
    let _ = s.similar("AAPL", None).await;
    e.req("GET", "/api/v1/stocks/AAPL/similar", &[]);
    let _ = s.etfs("aapl", None).await;
    e.req("GET", "/api/v1/stocks/aapl/etfs", &[]);
    let _ = s.profile("AAPL", None).await;
    e.req("GET", "/api/v1/stocks/AAPL/profile", &[]);
    let _ = s.sentiment("AAPL").await;
    e.req("GET", "/api/v1/stocks/AAPL/sentiment", &[]);
    s.what_changed("brk/b", WhatChangedOptions::new().form("10-Q").limit(3))
        .await
        .unwrap();
    e.req(
        "GET",
        "/api/v1/stocks/brk%2Fb/what-changed",
        &[("form", "10-Q"), ("limit", "3")],
    );
    let _ = s.entities("AAPL").await;
    e.req("GET", "/api/v1/stocks/AAPL/entities", &[]);
    let _ = s
        .graph("aapl", GetStockGraphOptions::new().depth(2).cap(50))
        .await;
    e.req(
        "GET",
        "/api/v1/stocks/AAPL/graph",
        &[("depth", "2"), ("cap", "50")],
    );
    let _ = s
        .ai_summary("AAPL", GetAISummaryOptions::new().depth("deep"))
        .await;
    e.req(
        "GET",
        "/api/v1/stocks/AAPL/ai-summary",
        &[("depth", "deep")],
    );
    let _ = s.metrics_breakdown("AAPL", "mentions", None).await;
    e.req("GET", "/api/v1/stocks/AAPL/metrics/mentions/breakdown", &[]);
    let _ = s
        .chart("AAPL", GetChartOptions::new().timeframe("1Y"))
        .await;
    e.req(
        "GET",
        "/api/v1/stocks/chart",
        &[("ticker", "AAPL"), ("timeframe", "1Y")],
    );
    let _ = s.market_status().await;
    e.req("GET", "/api/v1/stocks/market-status", &[]);
    let _ = s.fundamentals("AAPL", None).await;
    e.req("GET", "/api/v1/stocks/fundamentals", &[("ticker", "AAPL")]);
    let _ = s.fundamentals_history("AAPL", None).await;
    e.req(
        "GET",
        "/api/v1/stocks/fundamentals/history",
        &[("ticker", "AAPL")],
    );
    let _ = s.fundamentals_periods("AAPL").await;
    e.req(
        "GET",
        "/api/v1/stocks/fundamentals/periods",
        &[("ticker", "AAPL")],
    );
    let _ = s.current_fundamentals("AAPL").await;
    e.req(
        "GET",
        "/api/v1/stocks/fundamentals/current",
        &[("ticker", "AAPL")],
    );
    let _ = s.historical_revenue("AAPL").await;
    e.req(
        "GET",
        "/api/v1/stocks/fundamentals/historical/revenue",
        &[("ticker", "AAPL")],
    );
    let _ = s.fundamentals_pe("AAPL", None).await;
    e.req(
        "GET",
        "/api/v1/stocks/fundamentals/pe",
        &[("ticker", "AAPL")],
    );
    let _ = s
        .short_interest("GME", GetShortInterestOptions::new().limit(12))
        .await;
    e.req(
        "GET",
        "/api/v1/stocks/short-interest",
        &[("ticker", "GME"), ("limit", "12")],
    );
    let _ = s.float("GME").await;
    e.req("GET", "/api/v1/stocks/float", &[("ticker", "GME")]);
    let _ = s.short_volume("GME", None).await;
    e.req("GET", "/api/v1/stocks/short-volume", &[("ticker", "GME")]);
    let _ = s.kpis("tsla").await;
    e.req("GET", "/api/v1/stocks/TSLA/kpis", &[]);
    let _ = s.list_kpi_coverage().await;
    e.req("GET", "/api/v1/stocks/with-kpis", &[]);
    let _ = s.kpi_types("tsla").await;
    e.req("GET", "/api/v1/stocks/TSLA/kpis/types", &[]);
    let _ = s.options_summary("spy").await;
    e.req("GET", "/api/v1/stocks/SPY/options/summary", &[]);
    let _ = s
        .options_history("spy", GetOptionsHistoryOptions::new().window("2y"))
        .await;
    e.req(
        "GET",
        "/api/v1/stocks/SPY/options/history",
        &[("window", "2y")],
    );
    let _ = s
        .options_intraday_history(
            "spy",
            GetOptionsIntradayHistoryOptions::new().session("2026-11-20"),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/stocks/SPY/options/intraday-history",
        &[("session", "2026-11-20")],
    );
    let _ = s.rating("aapl").await;
    e.req("GET", "/api/v1/rating/AAPL", &[]);

    // ── documents (9) ──
    let d = c.documents();
    let _ = d
        .by_ticker("AAPL", GetByTickerOptions::new().days(3).limit(10))
        .await;
    e.req(
        "GET",
        "/api/v1/documents/ticker/AAPL",
        &[("days", "3"), ("limit", "10")],
    );
    let _ = d
        .by_ticker_range(
            "AAPL",
            &GetByTickerRangeOptions::new("2026-11-01", "2026-11-07"),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/documents/ticker/AAPL/range",
        &[("startDate", "2026-11-01"), ("endDate", "2026-11-07")],
    );
    let _ = d.by_entity("kb/person/1", None).await;
    e.req("GET", "/api/v1/documents/entity/kb%2Fperson%2F1", &[]);
    let _ = d.search("fed decision", None).await;
    e.req(
        "GET",
        "/api/v1/documents/search",
        &[("query", "fed decision")],
    );
    let _ = d.by_source("reddit", None).await;
    e.req("GET", "/api/v1/documents/source/reddit", &[]);
    let _ = d.stories(None).await;
    e.req("GET", "/api/v1/documents/stories", &[]);
    let _ = d.story_detail("abc 123").await;
    e.req("GET", "/api/v1/documents/stories/abc%20123", &[]);
    let _ = d
        .search_stories(&SearchStoriesOptions::new("chips").limit(5))
        .await;
    e.req(
        "GET",
        "/api/v1/documents/stories/search",
        &[("query", "chips"), ("limit", "5")],
    );
    let _ = d.stories_by_ticker("NVDA", None).await;
    e.req("GET", "/api/v1/documents/stories/ticker/NVDA", &[]);

    // ── etfs (6) ──
    let f = c.etfs();
    let _ = f.list().await;
    e.req("GET", "/api/v1/etfs", &[]);
    let _ = f.quote("qqq").await;
    e.req("GET", "/api/v1/etfs/QQQ/quote", &[]);
    let _ = f.holdings("qqq").await;
    e.req("GET", "/api/v1/etfs/QQQ/holdings", &[]);
    let _ = f.analyst_aggregate("qqq").await;
    e.req("GET", "/api/v1/etfs/QQQ/aggregates/analyst", &[]);
    let _ = f
        .insider_aggregate(
            "qqq",
            GetEtfInsiderAggregateOptions::new().lookback_days(90),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/etfs/QQQ/aggregates/insider",
        &[("lookbackDays", "90")],
    );
    let _ = f.sentiment_aggregate("qqq").await;
    e.req("GET", "/api/v1/etfs/QQQ/aggregates/sentiment", &[]);

    // ── institutional (10) ──
    let i = c.institutional();
    let _ = i.quarters().await;
    e.req("GET", "/api/v1/institutional/quarters", &[]);
    let _ = i.flows(None, None).await;
    e.req("GET", "/api/v1/institutional/flows", &[]);
    let _ = i.flows(Some("2026-06-30"), None).await;
    e.req(
        "GET",
        "/api/v1/institutional/flows",
        &[("reportDate", "2026-06-30")],
    );
    e.checked -= 1; // the same method twice
    let _ = i
        .holders(
            "AAPL",
            None,
            GetHoldersOptions::new().limit(25).sort_by("valueUsd"),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/institutional/holders/AAPL",
        &[("limit", "25"), ("sortBy", "valueUsd")],
    );
    let _ = i
        .holders_history("AAPL", GetHoldersHistoryOptions::new().quarters(8))
        .await;
    e.req(
        "GET",
        "/api/v1/institutional/holders/AAPL/history",
        &[("quarters", "8")],
    );
    let _ = i.activists("2026-06-30").await;
    e.req(
        "GET",
        "/api/v1/institutional/activist",
        &[("reportDate", "2026-06-30")],
    );
    let _ = i.bond_flows("2026-06-30").await;
    e.req(
        "GET",
        "/api/v1/institutional/bonds",
        &[("reportDate", "2026-06-30")],
    );
    let _ = i.option_flows("2026-06-30").await;
    e.req(
        "GET",
        "/api/v1/institutional/options",
        &[("reportDate", "2026-06-30")],
    );
    let _ = i.list_institutions(None).await;
    e.req("GET", "/api/v1/institutional/institutions", &[]);
    let _ = i
        .institution_detail(
            "Berkshire-Hathaway",
            GetInstitutionDetailOptions::new()
                .limit(10)
                .change_type(["NEW", "INCREASED"])
                .min_weight(0.5),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/institutional/institution/Berkshire-Hathaway",
        &[
            ("limit", "10"),
            ("changeType", "NEW,INCREASED"),
            ("minWeight", "0.5"),
        ],
    );
    let _ = i
        .institution_history(
            "Renaissance-Technologies",
            GetInstitutionHistoryOptions::new()
                .quarters(8)
                .tickers(["NVDA", "META"]),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/institutional/institution/Renaissance-Technologies/history",
        &[("quarters", "8"), ("tickers", "NVDA,META")],
    );

    // ── insider (3) ──
    let n = c.insider();
    let _ = n.activity(None).await;
    e.req("GET", "/api/v1/insider/activity", &[]);
    let _ = n
        .trades("nvda", GetInsiderTradesOptions::new().limit(10))
        .await;
    e.req("GET", "/api/v1/insider/trades/NVDA", &[("limit", "10")]);
    let _ = n
        .cluster_buys(GetInsiderOptions::new().lookback_days(30))
        .await;
    e.req(
        "GET",
        "/api/v1/insider/cluster-buys",
        &[("lookbackDays", "30")],
    );

    // ── politicians (5) ──
    let p = c.politicians();
    let _ = p
        .activity(GetPoliticianActivityOptions::new().limit(100).offset(200))
        .await;
    e.req(
        "GET",
        "/api/v1/politicians/activity",
        &[("limit", "100"), ("offset", "200")],
    );
    let _ = p.filings("nvda", None).await;
    e.req("GET", "/api/v1/politicians/filings/NVDA", &[]);
    let _ = p.directory(None).await;
    e.req("GET", "/api/v1/politicians/directory", &[]);
    let _ = p.members().await;
    e.req("GET", "/api/v1/politicians/members", &[]);
    let _ = p.member("Ro-Khanna", None).await;
    e.req("GET", "/api/v1/politicians/member/Ro-Khanna", &[]);

    // ── insights (6) ──
    let g = c.insights();
    let _ = g.stock("aapl", None).await;
    e.req("GET", "/api/v1/insights/stock/AAPL", &[]);
    let _ = g
        .stock_range(
            "aapl",
            &GetStockInsightsRangeOptions::new("2026-11-01", "2026-11-07").urgency("high"),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/insights/stock/AAPL/range",
        &[
            ("startDate", "2026-11-01"),
            ("endDate", "2026-11-07"),
            ("urgency", "high"),
        ],
    );
    let _ = g.market().await;
    e.req("GET", "/api/v1/insights/market", &[]);
    let _ = g.latest(GetLatestInsightsOptions::new().limit(20)).await;
    e.req("GET", "/api/v1/insights/latest", &[("limit", "20")]);
    let _ = g.user(None).await;
    e.req("GET", "/api/v1/insights/user", &[]);
    let _ = g.types("aapl").await;
    e.req("GET", "/api/v1/insights/stock/AAPL/types", &[]);

    // ── analyst (9) ──
    let a = c.analyst();
    let _ = a.consensus("amd").await;
    e.req("GET", "/api/v1/analyst/AMD/consensus", &[]);
    let _ = a
        .consensus_history(
            "amd",
            GetAnalystConsensusHistoryOptions::new()
                .from("2026-10-01")
                .to("2026-11-01"),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/analyst/AMD/consensus/history",
        &[("from", "2026-10-01"), ("to", "2026-11-01")],
    );
    let _ = a.called_it("amd", None).await;
    e.req("GET", "/api/v1/analyst/AMD/called-it", &[]);
    let _ = a.actions("amd", None).await;
    e.req("GET", "/api/v1/analyst/AMD/actions", &[]);
    let _ = a.estimates("amd").await;
    e.req("GET", "/api/v1/analyst/AMD/estimates", &[]);
    let _ = a.market_activity(None).await;
    e.req("GET", "/api/v1/analyst/activity", &[]);
    let _ = a
        .coverage("amd", GetAnalystCoverageOptions::new().lookback_days(365))
        .await;
    e.req(
        "GET",
        "/api/v1/analyst/AMD/coverage",
        &[("lookbackDays", "365")],
    );
    let _ = a.profile("dan-ives").await;
    e.req("GET", "/api/v1/analyst/people/dan-ives", &[]);
    let _ = a
        .calls(
            "dan-ives",
            GetAnalystCallsOptions::new().limit(25).offset(25),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/analyst/people/dan-ives/calls",
        &[("limit", "25"), ("offset", "25")],
    );

    // ── entity metrics (3) ──
    let m = c.entity_metrics();
    let _ = m.metrics("AAPL", None).await;
    e.req("GET", "/api/v2/metrics/entity/AAPL/metric/sentiment", &[]);
    let _ = m.distribution("AAPL", "mentions", None).await;
    e.req(
        "GET",
        "/api/v2/metrics/entity/AAPL/distribution/mentions",
        &[("dimension", "source")],
    );
    let _ = m.slices("Nancy-Pelosi", "mentions").await;
    e.req(
        "GET",
        "/api/v2/metrics/entity/Nancy-Pelosi/metric/mentions/slices",
        &[],
    );

    // ── news signals (4) ──
    let n = c.news_signals();
    let _ = n.event_counts("AAPL", None).await;
    e.req("GET", "/api/v2/metrics/entity/AAPL/event-counts", &[]);
    let _ = n.market_event_counts(None).await;
    e.req("GET", "/api/v2/metrics/market/event-counts", &[]);
    let _ = n
        .headline_scores("Jensen-Huang", NewsSignalsOptions::new().days(7))
        .await;
    e.req(
        "GET",
        "/api/v2/metrics/entity/Jensen-Huang/headline-scores",
        &[("days", "7")],
    );
    let _ = n
        .market_headline_scores(
            NewsSignalsOptions::new()
                .from("2026-11-01")
                .to("2026-11-22"),
        )
        .await;
    e.req(
        "GET",
        "/api/v2/metrics/market/headline-scores",
        &[("from", "2026-11-01"), ("to", "2026-11-22")],
    );

    // ── market mood (3) and summary (1) ──
    let _ = c.market_mood().get(None).await;
    e.req("GET", "/api/v2/market-mood", &[]);
    let _ = c.market_mood().sentiment_sectors().await;
    e.req("GET", "/api/v1/sentiment/sectors", &[]);
    let _ = c.market_mood().sentiment_breadth().await;
    e.req("GET", "/api/v1/sentiment/breadth", &[]);
    let _ = c.market_summary().get().await;
    e.req("GET", "/api/v1/market-summary", &[]);

    // ── pulse (5) ──
    let pulse = c.pulse();
    pulse
        .trending(
            PulseTrendingOptions::new()
                .window("30d")
                .kind("company")
                .limit(22),
        )
        .await
        .unwrap();
    e.req(
        "GET",
        "/api/v1/pulse/trending",
        &[("kind", "company"), ("window", "30d"), ("limit", "22")],
    );
    pulse
        .stock_products("brk/b", PulseStockProductsOptions::new().days(90))
        .await
        .unwrap();
    e.req("GET", "/api/v1/pulse/stocks/brk%2Fb", &[("days", "90")]);
    pulse
        .company_social(
            "A/B",
            PulseCompanySocialOptions::new().window("7d").series(false),
        )
        .await
        .unwrap();
    e.req(
        "GET",
        "/api/v1/pulse/companies/A%2FB/social",
        &[("window", "7d"), ("series", "false")],
    );
    pulse
        .entities(
            &["MSFT", "Google-Maps", "MSFT"],
            PulseEntitiesOptions::new().days(7),
        )
        .await
        .unwrap();
    e.req(
        "GET",
        "/api/v1/pulse/entities",
        &[("ids", "MSFT,Google-Maps,MSFT"), ("days", "7")],
    );
    pulse
        .discoveries(PulseDiscoveriesOptions::new().limit(5))
        .await
        .unwrap();
    e.req("GET", "/api/v1/pulse/discoveries", &[("limit", "5")]);

    // ── ontology (3) ──
    c.ontology().entity("Example/Slug").await.unwrap();
    e.req("GET", "/api/v1/ontology/entities/Example%2FSlug", &[]);
    let _ = c.ontology().popular_entities().await;
    e.req("GET", "/api/v1/ontology/entities/popular", &[]);
    let _ = c
        .ontology()
        .search_entities(
            "Tesla",
            SearchEntitiesOptions::new().r#type("company").limit(5),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/ontology/entities/search",
        &[("q", "Tesla"), ("type", "company"), ("limit", "5")],
    );

    // ── indexes (3) ──
    let _ = c.indexes().list().await;
    e.req("GET", "/api/v1/indexes", &[]);
    let _ = c.indexes().get("fed-sentiment").await;
    e.req("GET", "/api/v1/indexes/fed-sentiment", &[]);
    let _ = c.indexes().history("fed-sentiment", Some(30)).await;
    e.req(
        "GET",
        "/api/v1/indexes/fed-sentiment/history",
        &[("days", "30")],
    );

    // ── trackers (2) ──
    let _ = c.trackers().list().await;
    e.req("GET", "/api/v1/trackers", &[]);
    let _ = c
        .trackers()
        .get(
            "market-heatmap",
            TrackerGetParams::new()
                .scope("nasdaq100")
                .filter([("state", "TX"), ("category", "local")])
                .param("extra", 3),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/trackers/market-heatmap",
        &[
            ("scope", "nasdaq100"),
            ("filter", "state:TX,category:local"),
            ("extra", "3"),
        ],
    );

    // ── calendar (2) ──
    let _ = c.calendar().list().await;
    e.req("GET", "/api/v1/calendar", &[]);
    let _ = c.calendar().earnings(None).await;
    e.req("GET", "/api/v1/calendar/earnings", &[]);

    // ── earnings (5) ──
    let r = c.earnings();
    let _ = r
        .summaries("brk-a", GetEarningsSummariesOptions::new().limit(4))
        .await;
    e.req(
        "GET",
        "/api/v1/stocks/BRK-A/earnings-summaries",
        &[("limit", "4")],
    );
    let _ = r
        .recent(GetRecentEarningsOptions::new().days(7).limit(50))
        .await;
    e.req(
        "GET",
        "/api/v1/earnings/recent",
        &[("days", "7"), ("limit", "50")],
    );
    let _ = r.reactions("nvda").await;
    e.req("GET", "/api/v1/stocks/NVDA/earnings/reactions", &[]);
    let _ = r
        .statistics(GetEarningsStatisticsOptions::new().window("trailing_52w"))
        .await;
    e.req(
        "GET",
        "/api/v1/earnings/statistics",
        &[("window", "trailing_52w")],
    );
    let _ = r
        .ranked(
            GetRankedEarningsOptions::new()
                .reported_days(14)
                .upcoming_limit(5),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/earnings/ranked",
        &[("reportedDays", "14"), ("upcomingLimit", "5")],
    );

    // ── screener (4) ──
    let _ = c.screener().fields().await;
    e.req("GET", "/api/v1/screener/fields", &[]);
    let _ = c.screener().screens().await;
    e.req("GET", "/api/v1/screener/screens", &[]);
    let plan = ScreenerPlan::new(vec![ScreenerFilter::new("GTE")
        .field_name("SENTI_SCORE_7D")
        .value(13)]);
    let _ = c
        .screener()
        .run(&ScreenerExecuteOptions::new(plan.clone()).limit(25))
        .await;
    e.req("POST", "/api/v1/screener/execute", &[]);
    let _ = c
        .screener()
        .run_etfs(&ScreenerExecuteOptions::new(plan))
        .await;
    e.req("POST", "/api/v1/screener/etfs/execute", &[]);

    // ── options (1) ──
    let _ = c.options().overview().await;
    e.req("GET", "/api/v1/options/overview", &[]);

    assert_eq!(
        e.checked, 120,
        "one check per method of the Node SDK's surface"
    );
}

#[tokio::test]
async fn story_and_institutional_filters_combine_with_paging() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client(&fake);
    let mut e = Expect {
        fake: &fake,
        checked: 0,
    };

    let _ = c
        .documents()
        .stories(
            GetStoriesOptions::new()
                .ticker("NVDA")
                .filter_hours(48)
                .offset(5),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/documents/stories",
        &[("ticker", "NVDA"), ("filterHours", "48"), ("offset", "5")],
    );
    let _ = c
        .institutional()
        .list_institutions(ListInstitutionsOptions::new().q("A & B").limit(10))
        .await;
    e.req(
        "GET",
        "/api/v1/institutional/institutions",
        &[("q", "A & B"), ("limit", "10")],
    );
    let _ = c
        .institutional()
        .holders(
            "AAPL",
            None,
            GetHoldersOptions::new().limit(25).sort_by("sharesChange"),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/institutional/holders/AAPL",
        &[("limit", "25"), ("sortBy", "sharesChange")],
    );
}

#[tokio::test]
async fn analyst_activity_pages_and_joins_action_types() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client(&fake);
    let mut e = Expect {
        fake: &fake,
        checked: 0,
    };

    let _ = c
        .analyst()
        .market_activity(
            GetAnalystMarketActivityOptions::new()
                .lookback_days(7)
                .limit(10)
                .offset(0)
                .action_types(["UPGRADE", "DOWNGRADE"]),
        )
        .await;
    e.req(
        "GET",
        "/api/v1/analyst/activity",
        &[
            ("lookbackDays", "7"),
            ("limit", "10"),
            ("offset", "0"),
            ("actionTypes", "UPGRADE,DOWNGRADE"),
        ],
    );
    let _ = c
        .analyst()
        .market_activity(GetAnalystMarketActivityOptions::new().action_types(Vec::<String>::new()))
        .await;
    e.req("GET", "/api/v1/analyst/activity", &[]);
}

#[tokio::test]
async fn oversized_pulse_list_reaches_the_api_once() {
    let fake = FakeTransport::new();
    fake.json(
        400,
        r#"{"error":"too_many_ids","message":"Too many distinct entities"}"#,
    );
    let ids: Vec<_> = (0..61).map(|i| format!("Entity-{i}")).collect();
    let err = client(&fake)
        .pulse()
        .entities(&ids, None)
        .await
        .unwrap_err();
    assert_eq!(err.status(), Some(400));
    assert_eq!(err.code(), Some("too_many_ids"));
    assert_eq!(fake.count(), 1);
    assert_eq!(
        query_of(&fake.last()),
        vec![("ids".to_owned(), ids.join(","))]
    );
}

#[tokio::test]
async fn pulse_defaults_are_left_to_the_api() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client(&fake);
    let mut e = Expect {
        fake: &fake,
        checked: 0,
    };
    c.pulse().trending(None).await.unwrap();
    e.req("GET", "/api/v1/pulse/trending", &[]);
    c.pulse().stock_products("EX", None).await.unwrap();
    e.req("GET", "/api/v1/pulse/stocks/EX", &[]);
    c.pulse().company_social("EX", None).await.unwrap();
    e.req("GET", "/api/v1/pulse/companies/EX/social", &[]);
    c.pulse().entities(&["EX"], None).await.unwrap();
    e.req("GET", "/api/v1/pulse/entities", &[("ids", "EX")]);
    c.pulse().discoveries(None).await.unwrap();
    e.req("GET", "/api/v1/pulse/discoveries", &[]);
    c.stocks().what_changed("EX", None).await.unwrap();
    e.req("GET", "/api/v1/stocks/EX/what-changed", &[]);
}

#[tokio::test]
async fn defaults_the_client_fills_in() {
    let fake = FakeTransport::new();
    fake.always(200, "[]");
    let c = client(&fake);

    // metricType defaults to sentiment and rides in the path, not the query.
    let _ = c
        .entity_metrics()
        .metrics(
            "Instagram",
            MetricsOptions::new()
                .metric_type("app_rating")
                .start_time(1_700_000_000_000_i64)
                .max_data_points(30),
        )
        .await;
    let req = fake.last();
    assert_eq!(
        path_of(&req),
        "/api/v2/metrics/entity/Instagram/metric/app_rating"
    );
    assert_eq!(
        query_of(&req),
        vec![
            ("maxDataPoints".to_owned(), "30".to_owned()),
            ("startTime".to_owned(), "1700000000000".to_owned()),
        ]
    );
    fake.clear();

    // An explicit dimension replaces the default.
    let _ = c
        .entity_metrics()
        .distribution(
            "AAPL",
            "sentiment",
            MetricDistributionOptions::new().dimension("publisher"),
        )
        .await;
    assert_eq!(
        query_of(&fake.last()),
        vec![("dimension".to_owned(), "publisher".to_owned())]
    );
    fake.clear();

    // An empty list option is left out, as Node does.
    let _ = c
        .institutional()
        .institution_detail(
            "1067983",
            GetInstitutionDetailOptions::new().change_type(Vec::<String>::new()),
        )
        .await;
    assert!(query_of(&fake.last()).is_empty());
    fake.clear();

    // A category of "" is sent: it opens the universe across all categories.
    let _ = c
        .trackers()
        .get("institution-rankings", TrackerGetParams::new().category(""))
        .await;
    assert_eq!(
        query_of(&fake.last()),
        vec![("category".to_owned(), String::new())]
    );
}

#[tokio::test]
async fn chart_is_normalized_with_the_requested_or_default_timeframe() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    fake.json(200, r#"[{"timestamp": 1700000000000, "date": "2023-11-14", "open": 1, "high": 2, "low": 0.5, "close": 1.5, "volume": 100}]"#);
    let chart = c.stocks().chart("AAPL", None).await.unwrap();
    assert_eq!(chart.ticker, "AAPL");
    assert_eq!(chart.timeframe.unwrap(), "1M");
    assert_eq!(chart.data.len(), 1);
    assert_eq!(
        query_of(&fake.last()),
        vec![("ticker".into(), "AAPL".into())]
    );

    fake.json(200, "[]");
    let chart = c
        .stocks()
        .chart("AAPL", GetChartOptions::new().timeframe("MAX"))
        .await
        .unwrap();
    assert_eq!(chart.timeframe.unwrap(), "MAX");
    assert!(chart.data.is_empty());
}

#[tokio::test]
async fn detailed_lists_fill_the_legacy_name() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    fake.json(
        200,
        r#"[{"ticker":"A","simpleName":"Agilent","companyName":"Agilent Technologies, Inc."},
            {"ticker":"B","simpleName":"","companyName":"Bravo Corp"},
            {"ticker":"C","name":"Kept","simpleName":"Charlie","companyName":"Charlie Inc."}]"#,
    );
    let rows = c.stocks().list_detailed().await.unwrap();
    let names: Vec<&str> = rows.iter().map(|r| r.name.as_deref().unwrap()).collect();
    assert_eq!(names, ["Agilent", "Bravo Corp", "Kept"]);
}

#[tokio::test]
async fn unwrapped_lists_return_the_inner_payload() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    fake.json(
        200,
        r#"{"isPreview":false,"previewReason":null,"data":{"totalCount":0,"members":[]}}"#,
    );
    let dir = c.politicians().directory(None).await.unwrap();
    let dir = dir.unwrap();
    assert!(dir.members.is_empty());
    assert_eq!(dir.total_count, Some(0));
}

#[tokio::test]
async fn screener_posts_the_plan_as_json() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    fake.json(200, "{}");
    let plan = ScreenerPlan::new(vec![
        ScreenerFilter::new("GTE")
            .field_name("SENTI_SCORE_7D")
            .value(13),
        ScreenerFilter::new("IN")
            .field_name("ISSUER")
            .values(["iShares", "Vanguard"]),
    ])
    .sort(ScreenerSort::new("DESC").field_name("SENTI_SCORE_7D"));
    let _ = c
        .screener()
        .run(
            &ScreenerExecuteOptions::new(plan)
                .limit(25)
                .tickers(["AAPL"]),
        )
        .await;
    let req = fake.last();
    assert_eq!(req.header("Content-Type"), Some("application/json"));
    let body: serde_json::Value = serde_json::from_slice(req.body.as_ref().unwrap()).unwrap();
    assert_eq!(
        body,
        serde_json::json!({
            "plan": {
                "filters": [
                    {"fieldName": "SENTI_SCORE_7D", "op": "GTE", "value": 13.0},
                    {"fieldName": "ISSUER", "op": "IN", "values": ["iShares", "Vanguard"]}
                ],
                "sort": {"fieldName": "SENTI_SCORE_7D", "dir": "DESC"}
            },
            "tickers": ["AAPL"],
            "limit": 25
        })
    );
}

#[tokio::test]
async fn path_values_cannot_change_the_route() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client(&fake);
    for bad in ["", " ", ".", ".."] {
        let err = c.stocks().quote(bad).await.unwrap_err();
        assert!(
            matches!(err, sentisense::Error::InvalidRequest(_)),
            "{bad:?}: {err:?}"
        );
    }
    let err = c.entity_metrics().slices("AAPL", "..").await.unwrap_err();
    assert!(matches!(err, sentisense::Error::InvalidRequest(_)));
    for (sym, metric, dim) in [("AAPL", "sentiment", ".."), ("", "sentiment", "source")] {
        let err = c
            .entity_metrics()
            .mean_by(sym, metric, dim, None)
            .await
            .unwrap_err();
        assert!(matches!(err, sentisense::Error::InvalidRequest(_)));
    }
    let err = c
        .entity_metrics()
        .baselines("AAPL", "..")
        .await
        .unwrap_err();
    assert!(matches!(err, sentisense::Error::InvalidRequest(_)));
    let err = c
        .entity_metrics()
        .baselines(" ", "mentions")
        .await
        .unwrap_err();
    assert!(matches!(err, sentisense::Error::InvalidRequest(_)));
    let err = c.news_signals().event_counts(".", None).await.unwrap_err();
    assert!(matches!(err, sentisense::Error::InvalidRequest(_)));
    let err = c
        .news_signals()
        .headline_scores(" ", None)
        .await
        .unwrap_err();
    assert!(matches!(err, sentisense::Error::InvalidRequest(_)));
    assert_eq!(fake.count(), 0, "no request is sent for a refused value");

    // A value with slashes stays one encoded segment under /api/.
    let _ = c.trackers().get("../../../connect", None).await;
    assert_eq!(
        path_of(&fake.last()),
        "/api/v1/trackers/..%2F..%2F..%2Fconnect"
    );
}

#[tokio::test]
async fn fundamentals_pe_sends_only_what_was_set_ticker_first() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client(&fake);
    let s = c.stocks();

    let _ = s.fundamentals_pe("EXMP", None).await;
    let req = fake.last();
    assert_eq!(path_of(&req), "/api/v1/stocks/fundamentals/pe");
    assert_eq!(
        url::Url::parse(&req.url).unwrap().query(),
        Some("ticker=EXMP")
    );

    fake.clear();
    let _ = s
        .fundamentals_pe(
            "EXMP",
            GetFundamentalsPeOptions::new()
                .interval("annual")
                .range("10Y"),
        )
        .await;
    let req = fake.last();
    assert!(
        url::Url::parse(&req.url)
            .unwrap()
            .query()
            .unwrap()
            .starts_with("ticker=EXMP&"),
        "{}",
        req.url
    );
    assert_eq!(
        query_of(&req),
        vec![
            ("interval".to_owned(), "annual".to_owned()),
            ("range".to_owned(), "10Y".to_owned()),
            ("ticker".to_owned(), "EXMP".to_owned()),
        ]
    );

    fake.clear();
    let _ = s
        .fundamentals_pe(
            "EXMP",
            GetFundamentalsPeOptions::new()
                .from("2026-11-01")
                .to("2026-11-28"),
        )
        .await;
    assert_eq!(
        query_of(&fake.last()),
        vec![
            ("from".to_owned(), "2026-11-01".to_owned()),
            ("ticker".to_owned(), "EXMP".to_owned()),
            ("to".to_owned(), "2026-11-28".to_owned()),
        ]
    );
}

#[tokio::test]
async fn fundamentals_pe_refuses_range_with_from_or_to_before_any_request() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    for options in [
        GetFundamentalsPeOptions::new()
            .range("1Y")
            .from("2026-01-01"),
        GetFundamentalsPeOptions::new().range("1Y").to("2026-01-01"),
    ] {
        let err = c
            .stocks()
            .fundamentals_pe("EXMP", options)
            .await
            .unwrap_err();
        assert!(
            matches!(err, sentisense::Error::InvalidRequest(_)),
            "{err:?}"
        );
    }
    assert_eq!(fake.count(), 0);
    assert!(fake.blocked().is_empty());
}

#[tokio::test]
async fn mean_by_and_baselines_requests() {
    let fake = FakeTransport::new();
    fake.always(200, "{}");
    let c = client(&fake);
    let mut e = Expect {
        fake: &fake,
        checked: 0,
    };
    let m = c.entity_metrics();
    let _ = m.mean_by("AAPL", "sentiment", "source", None).await;
    e.req(
        "GET",
        "/api/v2/metrics/entity/AAPL/metric/sentiment/mean-by/source",
        &[],
    );
    let _ = m
        .mean_by(
            "AAPL",
            "sentiment",
            "publisher",
            MetricMeanByOptions::new()
                .start_time(1_700_000_000_000_i64)
                .end_time(1_700_600_000_000_i64)
                .weighting("mentions"),
        )
        .await;
    e.req(
        "GET",
        "/api/v2/metrics/entity/AAPL/metric/sentiment/mean-by/publisher",
        &[
            ("startTime", "1700000000000"),
            ("endTime", "1700600000000"),
            ("weighting", "mentions"),
        ],
    );
    let _ = m.baselines("Tim-Cook", "mentions").await;
    e.req(
        "GET",
        "/api/v2/metrics/entity/Tim-Cook/baselines/mentions",
        &[],
    );
}
