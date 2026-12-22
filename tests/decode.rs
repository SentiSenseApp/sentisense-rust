//! Recorded API responses decode into the typed models, end to end through the client where a
//! method returns them, and unknown fields stay readable.

mod common;

use common::{client, fixture, fixture_json, FakeTransport};
use sentisense::types::*;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

fn decode<T: DeserializeOwned>(value: &Value) -> T {
    match serde_json::from_value::<T>(value.clone()) {
        Ok(v) => v,
        Err(e) => panic!("{} failed to decode: {e}", std::any::type_name::<T>()),
    }
}

/// Serve `body` once and return the fake, so a test can call a method against it.
fn serving(body: &Value) -> FakeTransport {
    let fake = FakeTransport::new();
    fake.json(200, &body.to_string());
    fake
}

#[tokio::test]
async fn calendar_list() {
    let body = fixture_json("calendar_list_live.json");
    let list = client(&serving(&body)).calendar().list().await.unwrap();
    assert!(!list.calendars.is_empty());
    assert_eq!(
        list.calendars[0].path.as_deref().unwrap(),
        body["calendars"][0]["path"].as_str().unwrap()
    );
}

#[tokio::test]
async fn etf_quotes() {
    for name in ["etf_quote_qqq_live.json", "etf_quote_spy_live.json"] {
        let body = fixture_json(name);
        let q = client(&serving(&body)).etfs().quote("x").await.unwrap();
        assert_eq!(q.ticker, body["ticker"].as_str().unwrap());
        assert_eq!(q.current_price, body["currentPrice"].as_f64());
        assert_eq!(q.aum, body["aum"].as_i64());
        assert_eq!(q.timestamp, body["timestamp"].as_i64());
    }
}

#[tokio::test]
async fn holders_history() {
    let body = fixture_json("holders_history_live.json");
    let r = client(&serving(&body))
        .institutional()
        .holders_history("AAPL", None)
        .await
        .unwrap();
    assert_eq!(r.is_preview, body["isPreview"].as_bool().unwrap());
    assert_eq!(r.total_count, body["totalCount"].as_i64());
    assert_eq!(
        r.data.as_ref().unwrap().quarters.len(),
        body["data"]["quarters"].as_array().unwrap().len()
    );
    assert_eq!(
        r.data.as_ref().unwrap().quarters[0]
            .status
            .as_deref()
            .unwrap(),
        body["data"]["quarters"][0]["status"].as_str().unwrap()
    );
    if r.is_preview {
        assert_eq!(r.preview_reason.as_deref(), Some("PRO_REQUIRED"));
        assert!(r.upgrade.is_some());
    }
}

#[tokio::test]
async fn institutional_bonds_and_options() {
    let body = fixture_json("institutional_bonds.json");
    let r = client(&serving(&body))
        .institutional()
        .bond_flows("2026-06-30")
        .await
        .unwrap();
    assert_eq!(r.data.len(), body["data"].as_array().unwrap().len());
    assert_eq!(
        r.data[0].bond_tickers.as_deref().unwrap(),
        body["data"][0]["bondTickers"].as_str().unwrap()
    );

    let body = fixture_json("institutional_options.json");
    let r = client(&serving(&body))
        .institutional()
        .option_flows("2026-06-30")
        .await
        .unwrap();
    assert_eq!(r.data.len(), body["data"].as_array().unwrap().len());
    assert_eq!(
        r.data[0].ticker,
        body["data"][0]["ticker"].as_str().unwrap()
    );
}

#[tokio::test]
async fn metric_slices() {
    let body = fixture_json("metric_slices.json");
    let r = client(&serving(&body))
        .entity_metrics()
        .slices("AAPL", "mentions")
        .await
        .unwrap();
    assert_eq!(r.len(), body.as_array().unwrap().len());
    assert_eq!(
        r[0].dimension.as_deref().unwrap(),
        body[0]["dimension"].as_str().unwrap()
    );
    assert_eq!(
        r[1].values,
        vec!["Example Daily".to_owned(), "Sample Wire".to_owned()]
    );
    assert_eq!(
        r[0].display_name.as_deref().unwrap(),
        body[0]["displayName"].as_str().unwrap()
    );
}

#[tokio::test]
async fn options_history_intraday_overview_and_summary() {
    let body = fixture_json("options_history_live.json");
    let r = client(&serving(&body))
        .stocks()
        .options_history("SPY", None)
        .await
        .unwrap();
    assert_eq!(
        r.data.as_ref().unwrap().window.as_deref(),
        body["data"]["window"].as_str()
    );
    assert_eq!(
        r.data.as_ref().unwrap().series.len(),
        body["data"]["series"].as_array().unwrap().len()
    );

    let body = fixture_json("options_intraday_history.json");
    let r = client(&serving(&body))
        .stocks()
        .options_intraday_history("SPY", None)
        .await
        .unwrap();
    let data = r.data.expect("intraday payload");
    assert_eq!(
        data.series.len(),
        body["data"]["series"].as_array().unwrap().len()
    );

    let body = fixture_json("options_overview_live.json");
    let r = client(&serving(&body)).options().overview().await.unwrap();
    let data = r.data.expect("overview payload");
    assert_eq!(
        data.rows.len(),
        body["data"]["rows"].as_array().unwrap().len()
    );

    let body = fixture_json("options_summary_live.json");
    let r = client(&serving(&body))
        .stocks()
        .options_summary("SPY")
        .await
        .unwrap();
    let data = r.data.expect("summary payload");
    assert_eq!(data.as_of.as_deref(), body["data"]["asOf"].as_str());
}

#[tokio::test]
async fn options_summary_null_data_is_no_coverage() {
    let body = json!({"isPreview": false, "previewReason": null, "data": null});
    let r = client(&serving(&body))
        .stocks()
        .options_summary("ZZZZ")
        .await
        .unwrap();
    assert!(r.data.is_none());
}

#[test]
fn options_listing_status_and_dossier_allowance() {
    let all = fixture_json("response_additions.json");
    for (key, status, date) in [
        ("optionsDelisted", Some("DELISTED"), Some("2026-08-05")),
        ("optionsDelistedUnknownDate", Some("DELISTED"), None),
        ("optionsListed", None, None),
    ] {
        let r: PreviewResponse<Option<OptionsSummary>> = decode(&all[key]);
        let data = r.data.unwrap();
        assert_eq!(data.listing_status.as_deref(), status, "{key}");
        assert_eq!(data.delisted_date.as_deref(), date, "{key}");
        assert_eq!(data.as_of.as_deref(), Some("2026-08-04"));
    }
    for (key, preview, remaining, resets_at) in [
        ("optionsAllowanceFull", false, 7, 1_796_101_200),
        ("optionsAllowancePreview", true, 0, 1_793_505_600),
        ("optionsAllowanceSample", false, 4, 1_796_101_200),
    ] {
        let r: PreviewResponse<Option<OptionsSummary>> = decode(&all[key]);
        assert_eq!(r.is_preview, preview);
        let allowance = r.dossier_allowance.unwrap();
        assert_eq!(allowance.limit.unwrap(), 10);
        assert_eq!(allowance.remaining.unwrap(), remaining);
        assert_eq!(allowance.resets_at.unwrap(), resets_at);
    }
}

#[test]
fn analyst_estimates_with_and_without_newer_fields() {
    let all = fixture_json("response_additions.json");
    let r: PreviewResponse<Option<AnalystEstimatesResponse>> = decode(&all["estimates"]);
    assert_eq!(
        r.data.as_ref().unwrap().surprises[0].surprise_pct,
        Some(3.29)
    );
    assert_eq!(
        r.data.as_ref().unwrap().surprises[0].surprise_percent,
        Some(0.03)
    );
    assert_eq!(
        r.data.as_ref().unwrap().surprises[1].surprise_pct,
        Some(50.0)
    );
    assert_eq!(r.data.as_ref().unwrap().surprises[2].surprise_pct, None);
    let legacy: PreviewResponse<Option<AnalystEstimatesResponse>> = decode(&all["estimatesLegacy"]);
    assert_eq!(
        legacy.data.as_ref().unwrap().surprises[0].surprise_pct,
        None
    );
    assert_eq!(
        legacy.data.as_ref().unwrap().surprises[0].surprise_percent,
        Some(0.03)
    );

    let share = fixture_json("share_classes_live.json");
    let r: PreviewResponse<Option<AnalystEstimatesResponse>> = decode(&share["estimatesBrkA"]);
    assert_eq!(r.data.as_ref().unwrap().ticker.as_deref(), Some("BRK.B"));
    assert_eq!(
        r.data.as_ref().unwrap().estimates[0].period_type.as_deref(),
        Some("CURRENT_QUARTER")
    );
    let r: PreviewResponse<Option<AnalystEstimatesResponse>> = decode(&share["estimatesLegacy"]);
    assert_eq!(r.data.as_ref().unwrap().ticker, None);
    assert_eq!(
        r.data.as_ref().unwrap().surprises[0].surprise_pct,
        Some(17.35)
    );
}

#[test]
fn earnings_summaries_envelopes() {
    // These entries are trimmed to test the envelope's count, so read their rows as JSON.
    let all = fixture_json("response_additions.json");
    for (key, count) in [
        ("earningsSummaries", Some(9)),
        ("earningsSummariesEmpty", Some(0)),
        ("earningsSummariesLegacy", None),
    ] {
        let r: PreviewResponse<Vec<Value>> = decode(&all[key]);
        assert!(!r.is_preview);
        assert_eq!(r.total_count, count, "{key}");
        assert!(r.data.iter().all(|row| row.get("totalCount").is_none()));
    }
    // Recorded responses decode into the typed envelope.
    let share = fixture_json("share_classes_live.json");
    let r: EarningsSummariesResponse = decode(&share["earningsSummariesBrkA"]);
    assert_eq!(r.ticker.as_deref(), Some("BRK.B"));
    assert!(r.data.is_empty());
    assert_eq!(r.total_count, Some(0));
    let r: EarningsSummariesResponse = decode(&share["earningsSummariesGoog"]);
    assert_eq!(r.ticker.as_deref(), Some("GOOGL"));
    assert_eq!(r.data.len(), 1);
    assert_eq!(
        r.data[0].fiscal_period.as_deref().unwrap(),
        share["earningsSummariesGoog"]["data"][0]["fiscalPeriod"]
            .as_str()
            .unwrap()
    );
    let r: EarningsSummariesResponse = decode(&share["earningsSummariesLegacy"]);
    assert_eq!(r.ticker, None);
}

#[tokio::test]
async fn institution_detail_is_typed() {
    let all = fixture_json("response_additions.json");
    let r = client(&serving(&all["institutionDetail"]))
        .institutional()
        .institution_detail("1067983", None)
        .await
        .unwrap();
    assert_eq!(r.data.as_ref().unwrap().positions_held, Some(3));
    assert_eq!(r.data.as_ref().unwrap().holdings_count, Some(4));
    assert_eq!(r.data.as_ref().unwrap().sold_out_positions, Some(1));
    assert_eq!(r.data.as_ref().unwrap().holdings.len(), 1);
}

#[tokio::test]
async fn institution_detail_option_legs_and_successor() {
    let body = json!({
        "isPreview": false,
        "previewReason": null,
        "data": {
            "filerCik": "0000000001",
            "displayName": "Example Capital",
            "positionsHeld": 2,
            "holdings": [{"ticker": "AAA", "valueUsd": 100, "portfolioWeight": 60}],
            "optionPositions": [
                {"ticker": "BBB", "putCall": "PUT", "valueUsd": 50, "shares": 10, "changeType": "NEW"}
            ],
            "successor": {"filerCik": "0000000002", "displayName": "Example Holdings", "urlSlug": "Example-Holdings"},
            "predecessors": [{"filerCik": "0000000003", "displayName": "Old Example", "urlSlug": null}]
        }
    });
    let r = client(&serving(&body))
        .institutional()
        .institution_detail("Example-Capital", None)
        .await
        .unwrap();
    assert!(!r.is_preview);
    let d = r.data.as_ref().unwrap();
    assert_eq!(d.positions_held, Some(2));
    assert_eq!(d.holdings[0].ticker.as_deref(), Some("AAA"));
    let leg = &d.option_positions[0];
    assert_eq!(leg.ticker.as_deref(), Some("BBB"));
    assert_eq!(leg.put_call.as_deref(), Some("PUT"));
    assert_eq!(leg.value_usd, Some(50));
    assert_eq!(leg.shares, Some(10));
    assert_eq!(leg.change_type.as_deref(), Some("NEW"));
    assert!(leg.extra.is_empty());
    let successor = d.successor.as_ref().unwrap();
    assert_eq!(successor.url_slug.as_deref(), Some("Example-Holdings"));
    assert_eq!(successor.filer_cik.as_deref(), Some("0000000002"));
    let predecessors = &d.predecessors;
    assert_eq!(predecessors[0].display_name.as_deref(), Some("Old Example"));
    assert_eq!(predecessors[0].url_slug, None);
    assert!(d.extra.is_empty(), "{:?}", d.extra);
}

#[tokio::test]
async fn story_detail_is_typed() {
    let body = json!({
        "id": "c1",
        "createdAt": 1764000000000_i64,
        "lastUpdatedAt": null,
        "title": "Example story",
        "summarizedContent": "Summary",
        "narrativeBody": "Body [doc1]",
        "bullishView": "",
        "bearishView": "Bear case",
        "aspectPerspectives": [{
            "aspectName": "Guidance",
            "aspectType": "PRIMARY",
            "bullishView": {"hook": "h", "risksOrCatalysts": ["c"], "conclusion": "k", "confidence": 0.7},
            "bearishView": {"hook": "", "risksOrCatalysts": [], "conclusion": "", "confidence": 0}
        }],
        "citationLinks": {"doc1": "https://example.com/a"},
        "averageSentiment": 0.25,
        "momentumScore": null,
        "aiConfidence": 0.8,
        "clusterSize": 3,
        "sourcesList": ["NEWS"],
        "primaryCategory": null,
        "primaryEventType": "EARNINGS",
        "eventTypes": [{"type": "EARNINGS", "share": 0.6}],
        "dominantEventType": "EARNINGS",
        "publishersList": ["Example Wire"],
        "primaryPublisher": null,
        "topPublishers": ["Example Wire"],
        "tickers": ["EXMP"],
        "displayTickers": ["Example Corp (EXMP)"],
        "primaryEntityNames": ["Example"],
        "relatedEntities": [
            {"entityId": "e1", "name": "Example", "ticker": null, "type": "PERSON", "isPrimary": false, "frequency": null}
        ],
        "archived": false,
        "totalDocuments": 3,
        "storySource": "AI",
        "isLive": false,
        "timeline": [{"publishedAt": 1764000000000_i64, "updateType": "INITIAL", "content": "First"}]
    });
    let story = client(&serving(&body))
        .documents()
        .story_detail("c1")
        .await
        .unwrap();
    assert_eq!(story.title.as_deref().unwrap(), "Example story");
    assert_eq!(story.created_at.unwrap(), 1_764_000_000_000);
    assert_eq!(story.last_updated_at, None);
    assert_eq!(
        story.citation_links.get("doc1").map(String::as_str),
        Some("https://example.com/a")
    );
    assert_eq!(
        story.aspect_perspectives[0]
            .bullish_view
            .as_ref()
            .unwrap()
            .hook
            .as_deref()
            .unwrap(),
        "h"
    );
    assert_eq!(
        story.aspect_perspectives[0]
            .bearish_view
            .as_ref()
            .unwrap()
            .confidence
            .unwrap(),
        0.0
    );
    let shares = story.event_types;
    assert_eq!(shares[0].event_type.as_deref().unwrap(), "EARNINGS");
    assert_eq!(shares[0].share.unwrap(), 0.6);
    assert_eq!(story.related_entities[0].ticker, None);
    assert_eq!(
        story.related_entities[0].entity_type.as_deref().unwrap(),
        "PERSON"
    );
    assert_eq!(story.related_entities[0].frequency, None);
    assert_eq!(story.primary_category, None);
    assert_eq!(story.primary_publisher, None);
    assert_eq!(story.bullish_view.as_deref().unwrap(), "");
    assert_eq!(story.timeline[0].published_at.unwrap(), 1_764_000_000_000);
    assert_eq!(story.timeline[0].update_type.as_deref().unwrap(), "INITIAL");
    // The deprecated duplicate is not declared; it stays readable in `extra`.
    assert_eq!(
        story.extra.keys().collect::<Vec<_>>(),
        vec!["dominantEventType"]
    );
    // Absent classification fields decode as None.
    let mut older = body.clone();
    older.as_object_mut().unwrap().remove("eventTypes");
    older.as_object_mut().unwrap().remove("primaryEventType");
    let story: StoryDetail = decode(&older);
    assert!(story.event_types.is_empty());
    assert_eq!(story.primary_event_type, None);
}

#[tokio::test]
async fn historical_revenue_is_typed() {
    let body = json!({
        "ticker": "AAPL",
        "timeframe": "quarterly",
        "count": 1,
        "reason": null,
        "dataSource": "",
        "dataPoints": [{
            "fiscalPeriod": "Q4",
            "fiscalYear": "2026",
            "endDate": "2026-09-26",
            "filingDate": "2026-10-30",
            "revenue": 1000,
            "grossProfit": 400,
            "operatingIncome": 300,
            "netIncome": 250,
            "eps": 1.5,
            "reportedCurrency": "USD"
        }]
    });
    let r = client(&serving(&body))
        .stocks()
        .historical_revenue("AAPL")
        .await
        .unwrap();
    assert_eq!(r.ticker, "AAPL");
    assert_eq!(r.count.unwrap(), 1);
    assert_eq!(r.reason, None);
    let p = &r.data_points[0];
    assert_eq!(p.fiscal_period.as_deref(), Some("Q4"));
    assert_eq!(p.end_date.as_deref(), Some("2026-09-26"));
    assert_eq!(p.revenue, Some(1000.0));
    assert_eq!(p.gross_profit, Some(400.0));
    assert_eq!(p.eps, Some(1.5));
    assert_eq!(p.reported_currency.as_deref(), Some("USD"));
    assert!(p.extra.is_empty());
}

#[tokio::test]
async fn fundamentals_pe_quarterly() {
    let all = fixture_json("fundamentals_pe.json");
    let pe = client(&serving(&all["quarterly"]))
        .stocks()
        .fundamentals_pe("EXMP", None)
        .await
        .unwrap();
    assert_eq!(pe.trailing.as_ref().unwrap().pe_ratio, Some(30.0));
    assert_eq!(
        pe.forward
            .as_ref()
            .unwrap()
            .fy1
            .as_ref()
            .and_then(|y| y.estimate_mean),
        Some(7.8)
    );
    assert_eq!(
        pe.history.as_ref().unwrap().points[0]
            .period_end_date
            .as_deref(),
        Some("2025-09-27")
    );
    assert_eq!(pe.history.as_ref().unwrap().points[1].filing_date, None);
    assert!(
        pe.extra.is_empty()
            && pe.trailing.as_ref().unwrap().extra.is_empty()
            && pe.forward.as_ref().unwrap().extra.is_empty()
    );
    assert!(pe
        .history
        .as_ref()
        .unwrap()
        .points
        .iter()
        .all(|p| p.extra.is_empty()));
    // Serializing gives back the wire shape, `epsTTM` and `epsNTM` spelled as sent.
    let back = serde_json::to_value(&pe).unwrap();
    assert_eq!(
        back["trailing"]["epsTTM"],
        all["quarterly"]["trailing"]["epsTTM"]
    );
    assert_eq!(
        back["forward"]["epsNTM"],
        all["quarterly"]["forward"]["epsNTM"]
    );
}

#[test]
fn fundamentals_pe_free_key_has_no_fiscal_years() {
    let all = fixture_json("fundamentals_pe.json");
    let pe: FundamentalsPe = decode(&all["weekly_free_key"]);
    assert_eq!(pe.forward.as_ref().unwrap().fy1, None);
    assert_eq!(pe.forward.as_ref().unwrap().fy2, None);
    assert!(pe.trailing.as_ref().unwrap().not_meaningful.unwrap());
    assert_eq!(pe.trailing.as_ref().unwrap().pe_ratio, None);
    assert_eq!(pe.history.as_ref().unwrap().range, None);
    for point in &pe.history.as_ref().unwrap().points {
        assert_eq!(point.fiscal_year, None);
        assert_eq!(point.fiscal_period, None);
        assert_eq!(point.period_end_date, None);
        assert_eq!(point.filing_date, None);
        assert_eq!(point.q4_derived, None);
    }
}

#[test]
fn fundamentals_pe_fund_answers_with_reasons() {
    let all = fixture_json("fundamentals_pe.json");
    let pe: FundamentalsPe = decode(&all["fund"]);
    assert_eq!(
        pe.trailing.as_ref().unwrap().unavailable_reason.as_deref(),
        Some("NO_STATEMENTS")
    );
    assert_eq!(
        pe.forward.as_ref().unwrap().unavailable_reason.as_deref(),
        Some("NO_ESTIMATES")
    );
    assert!(pe.history.as_ref().unwrap().points.is_empty());
    assert_eq!(pe.history.as_ref().unwrap().first_date, None);
}

#[test]
fn screener_row_mention_counts_keep_their_wire_names() {
    let row = json!({
        "ticker": "EXMP",
        "mentionsLast3D": 42,
        "mentionsPrior3D": 0
    });
    let r: ScreenerRow = decode(&row);
    assert_eq!(r.mentions_last3_d, Some(42));
    assert_eq!(r.mentions_prior3_d, Some(0));
    assert!(r.extra.is_empty(), "{:?}", r.extra);
    let back = serde_json::to_value(&r).unwrap();
    assert_eq!(back["mentionsLast3D"], json!(42));
    assert_eq!(back["mentionsPrior3D"], json!(0));
    let r: ScreenerRow = decode(&json!({"ticker": "EXMP", "mentionsLast3D": null}));
    assert_eq!(r.mentions_last3_d, None);
    assert_eq!(r.mentions_prior3_d, None);
}

#[test]
fn analyst_actions_price_targets() {
    let all = fixture_json("response_additions.json");
    for key in [
        "analystActions",
        "analystActionsPreview",
        "analystActionsLegacy",
    ] {
        let r: PreviewResponse<Vec<AnalystAction>> = decode(&all[key]);
        assert_eq!(
            r.data.len(),
            all[key]["data"].as_array().unwrap().len(),
            "{key}"
        );
        for (row, raw) in r.data.iter().zip(all[key]["data"].as_array().unwrap()) {
            assert_eq!(row.price_target, raw["priceTarget"].as_f64(), "{key}");
            assert_eq!(
                row.prior_price_target,
                raw["priorPriceTarget"].as_f64(),
                "{key}"
            );
        }
    }
}

#[tokio::test]
async fn share_classes_on_profiles_and_detailed_rows() {
    let share = fixture_json("share_classes_live.json");
    let p: StockProfile = decode(&share["profileBrkA"]);
    let classes: Vec<(String, bool)> = p
        .share_classes
        .into_iter()
        .map(|c| (c.ticker, c.primary.unwrap()))
        .collect();
    assert_eq!(
        classes,
        vec![("BRK.B".into(), true), ("BRK.A".into(), false)]
    );
    let p: StockProfile = decode(&share["profileAapl"]);
    assert!(p.share_classes.is_empty());

    let rows = client(&serving(&share["detailedRows"]))
        .stocks()
        .list_detailed()
        .await
        .unwrap();
    let aapl = rows.iter().find(|r| r.ticker == "AAPL").unwrap();
    assert_eq!(aapl.simple_name.as_deref(), Some("Apple"));
    assert!(aapl.share_classes.is_empty());
    let googl = rows.iter().find(|r| r.ticker == "GOOGL").unwrap();
    assert_eq!(googl.share_classes[1].ticker, "GOOG");
}

#[tokio::test]
async fn stock_graph() {
    let body = fixture_json("stock_graph_aapl_live.json");
    let g = client(&serving(&body))
        .stocks()
        .graph("AAPL", None)
        .await
        .unwrap();
    assert_eq!(g.ticker, "AAPL");
    assert_eq!(g.nodes.len(), body["nodes"].as_array().unwrap().len());
    assert_eq!(g.edges.len(), body["edges"].as_array().unwrap().len());
    // A trimmed graph keeps the groups that were sent.
    let additions = fixture_json("response_additions.json");
    let trimmed: StockGraph = decode(&additions["stockGraph"]);
    let groups = trimmed.groups.unwrap();
    assert!(groups.people.is_empty());
    let products = &additions["stockGraph"]["groups"]["products"];
    assert_eq!(groups.products, decode::<Vec<String>>(products));
}

/// The rows `ontology().popular_entities()` returns: the documented fields, with and without
/// the deprecated `id` and the nullable ones.
#[tokio::test]
async fn popular_entities() {
    let body = json!([
        {
            "id": "kb/person/65",
            "displayName": "Elon Musk",
            "type": "PERSON",
            "relatedStock": "TSLA",
            "iconUrl": null,
            "title": null,
            "category": null,
            "urlSlug": "Elon-Musk"
        },
        {
            "displayName": "The Federal Reserve",
            "type": "ORGANIZATION",
            "urlSlug": null,
            "relatedStock": null
        }
    ]);
    let rows = client(&serving(&body))
        .ontology()
        .popular_entities()
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].display_name.as_deref().unwrap(), "Elon Musk");
    assert_eq!(rows[0].r#type.as_deref().unwrap(), "PERSON");
    assert_eq!(rows[0].url_slug.as_deref(), Some("Elon-Musk"));
    assert_eq!(rows[0].related_stock.as_deref(), Some("TSLA"));
    assert_eq!(
        rows[1].display_name.as_deref().unwrap(),
        "The Federal Reserve"
    );
    assert_eq!(rows[1].url_slug, None);
}

/// The rows `stocks().entities()` returns, as the stocks docs list them.
#[tokio::test]
async fn stock_entities() {
    let body = json!([
        {
            "id": "kb/person/1",
            "displayName": "Tim Cook",
            "type": "PERSON",
            "relatedStock": "AAPL",
            "urlSlug": "Tim-Cook",
            "title": "CEO",
            "category": null,
            "iconUrl": null
        },
        {
            "id": "kb/product/7",
            "displayName": "App Store",
            "type": "PRODUCT_OR_SERVICE",
            "relatedStock": "AAPL",
            "urlSlug": "App-Store",
            "title": null,
            "category": "Digital marketplace",
            "appId": "123456789"
        }
    ]);
    let rows = client(&serving(&body))
        .stocks()
        .entities("AAPL")
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].display_name.as_deref().unwrap(), "Tim Cook");
    assert_eq!(rows[0].title.as_deref(), Some("CEO"));
    assert_eq!(rows[0].url_slug.as_deref(), Some("Tim-Cook"));
    assert_eq!(rows[1].r#type.as_deref().unwrap(), "PRODUCT_OR_SERVICE");
    assert_eq!(rows[1].category.as_deref(), Some("Digital marketplace"));
    assert_eq!(rows[1].app_id.as_deref(), Some("123456789"));
    // The id is not an address, so it is not typed. It stays readable, like any undeclared field.
    assert_eq!(rows[1].extra["id"], "kb-product-7");
}

#[tokio::test]
async fn sentiment_sectors_and_breadth() {
    let body = fixture_json("sentiment_sectors.json");
    let r = client(&serving(&body))
        .market_mood()
        .sentiment_sectors()
        .await
        .unwrap();
    assert_eq!(r.sectors.len(), body["sectors"].as_array().unwrap().len());
    assert_eq!(
        r.sectors[0].sector,
        body["sectors"][0]["sector"].as_str().map(str::to_owned)
    );
    let energy = &r.sectors[0];
    let shifts: Vec<(Option<&str>, Option<&str>)> = energy
        .score_shifts
        .iter()
        .map(|s| (s.ticker.as_deref(), s.category.as_deref()))
        .collect();
    assert_eq!(shifts[0], (Some("EXMP"), Some("improving")));
    assert_eq!(shifts.last().unwrap().1, Some("deteriorating"));
    let first = &energy.score_shifts[0];
    assert_eq!(first.score30d, Some(4.1));
    assert_eq!(first.score7d_label.as_deref(), Some("Strong Bullish"));
    assert_eq!(first.score_change7d, Some(37.0));
    assert_eq!(first.mentions7d, Some(628));
    assert!(first.extra.is_empty(), "{:?}", first.extra);
    let top = &energy.most_mentioned[0];
    assert_eq!(top.ticker.as_deref(), Some("EXMP"));
    assert_eq!(top.mention_share, Some(0.157));
    assert!(top.extra.is_empty(), "{:?}", top.extra);
    for row in &r.sectors {
        assert!(row.extra.is_empty(), "{:?}", row.extra);
        for m in row.most_mentioned.iter() {
            assert!(m.extra.is_empty(), "{:?}", m.extra);
        }
    }

    let body = fixture_json("sentiment_breadth.json");
    let r = client(&serving(&body))
        .market_mood()
        .sentiment_breadth()
        .await
        .unwrap();
    assert_eq!(r.series.len(), body["series"].as_array().unwrap().len());
    assert_eq!(
        r.latest.unwrap().date,
        body["latest"]["date"].as_str().map(str::to_owned)
    );
}

#[tokio::test]
async fn news_event_counts() {
    for name in [
        "news_entity_event_counts.json",
        "news_market_event_counts.json",
    ] {
        let body = fixture_json(name);
        let signals = client(&serving(&body));
        let r = if name.contains("market") {
            signals.news_signals().market_event_counts(None).await
        } else {
            signals.news_signals().event_counts("NVDA", None).await
        }
        .unwrap();
        assert!(!r.is_preview, "{name}");
        assert_eq!(r.preview_reason, None);
        let d = r.data.as_ref().unwrap();
        assert_eq!(
            d.entity.as_deref().unwrap(),
            body["data"]["entity"].as_str().unwrap()
        );
        assert_eq!(
            (d.from.as_deref().unwrap(), d.to.as_deref().unwrap()),
            ("2026-11-21", "2026-11-23")
        );
        assert_eq!(d.as_of.as_deref(), Some("2026-11-23"));
        assert_eq!(d.timezone.as_deref().unwrap(), "America/New_York");
        assert_eq!(d.coverage_start, None);
        assert_eq!(d.categories.len(), 7);
        assert_eq!(d.categories[3].key.as_deref().unwrap(), "DEALS");
        assert_eq!(d.categories[3].event_types, ["MA", "DEAL", "FINANCING"]);
        assert_eq!(d.days.len(), 2);
        for day in &d.days {
            // Every category key is present, and they add up to with_event.
            for c in &d.categories {
                assert!(
                    day.categories.contains_key(c.key.as_ref().unwrap()),
                    "{name} {}",
                    day.date.as_deref().unwrap()
                );
            }
            assert_eq!(
                day.categories.values().sum::<i64>(),
                day.with_event.unwrap()
            );
            assert_eq!(
                day.classified.unwrap() - day.no_event.unwrap(),
                day.with_event.unwrap()
            );
        }
        // Decoded and written back out, the payload is unchanged.
        assert_eq!(serde_json::to_value(d).unwrap(), body["data"]);
    }
}

#[tokio::test]
async fn news_headline_scores() {
    for name in [
        "news_entity_headline_scores.json",
        "news_market_headline_scores.json",
    ] {
        let body = fixture_json(name);
        let signals = client(&serving(&body));
        let r = if name.contains("market") {
            signals.news_signals().market_headline_scores(None).await
        } else {
            signals.news_signals().headline_scores("NVDA", None).await
        }
        .unwrap();
        let d = r.data.as_ref().unwrap();
        assert_eq!(
            d.entity.as_deref().unwrap(),
            body["data"]["entity"].as_str().unwrap()
        );
        assert_eq!(d.scores.len(), 3);
        let resolution = &d.scores[2];
        assert_eq!(resolution.key.as_deref().unwrap(), "RESOLUTION");
        assert_eq!(resolution.strong_from.unwrap(), 70.0);
        assert_eq!(
            resolution.strong_label.as_deref().unwrap(),
            "agreed with conditions or final"
        );
        assert!(!resolution.levels[0].strong.unwrap());
        assert_eq!(
            (resolution.levels[0].from.unwrap(), resolution.levels[0].to),
            (40.0, Some(70.0))
        );
        assert_eq!(
            resolution.levels[2].to, None,
            "the top level has no upper bound"
        );
        for day in &d.days {
            assert!(day.rated.unwrap() <= day.headlines.unwrap());
            for score in &d.scores {
                let counts = &day.scores[score.key.as_ref().unwrap()];
                assert_eq!(counts.levels.len(), score.levels.len());
                let strong: i64 = counts
                    .levels
                    .iter()
                    .zip(&score.levels)
                    .filter(|(_, level)| level.strong.unwrap())
                    .map(|(n, _)| n)
                    .sum();
                assert_eq!(
                    strong,
                    counts.strong.unwrap(),
                    "{name} {} {}",
                    day.date.as_deref().unwrap(),
                    score.key.as_deref().unwrap()
                );
            }
        }
        assert_eq!(serde_json::to_value(d).unwrap(), body["data"]);
    }
}

#[tokio::test]
async fn news_signals_free_preview() {
    let mut body = fixture_json("news_entity_event_counts.json");
    body["isPreview"] = json!(true);
    body["previewReason"] = json!("PRO_REQUIRED");
    body["upgrade"] = json!({"plan": "PRO", "message": "Upgrade for any window up to 366 days",
        "url": "https://sentisense.ai/pricing"});
    let fake = serving(&body);
    let r = client(&fake)
        .news_signals()
        .event_counts("NVDA", NewsSignalsOptions::new().days(90))
        .await
        .unwrap();
    assert!(r.is_preview);
    assert_eq!(r.preview_reason.as_deref(), Some("PRO_REQUIRED"));
    assert_eq!(r.upgrade.unwrap().plan.as_deref(), Some("PRO"));
    assert_eq!(
        r.data.as_ref().unwrap().days.len(),
        2,
        "the payload keeps the same shape"
    );
}

// ── forward compatibility and the hand-written envelopes ──

#[test]
fn price_expiration_uses_epoch_seconds() {
    let body = json!({"ticker": "AAPL", "expiresEpochSecond": 2_200_000_000_i64});
    let price: StockPrice = decode(&body);
    assert_eq!(price.expires_epoch_second, Some(2_200_000_000));
    assert!(!price.extra.contains_key("expiresEpochSecond"));
    assert_eq!(serde_json::to_value(price).unwrap(), body);
    let legacy: StockPrice = decode(&json!({"ticker": "AAPL"}));
    assert_eq!(legacy.expires_epoch_second, None);
}

#[test]
fn plan_purchase_distinguishes_false_from_absent() {
    for flag in [true, false] {
        let body = json!({"ticker": "AAPL", "isPlanPurchase": flag});
        let trade: InsiderTrade = decode(&body);
        assert_eq!(trade.is_plan_purchase, Some(flag));
        assert!(!trade.extra.contains_key("isPlanPurchase"));
        assert_eq!(serde_json::to_value(trade).unwrap(), body);
    }
    let legacy: InsiderTrade = decode(&json!({"ticker": "AAPL"}));
    assert_eq!(legacy.is_plan_purchase, None);
}

#[tokio::test]
async fn fiscal_years_and_sort_only_screens_decode_without_an_issue() {
    let fake = FakeTransport::new();
    fake.json(
        200,
        r#"{"ticker":"AAPL","periods":[{"fiscalPeriod":"Q4","fiscalYear":"2026"}]}"#,
    )
    .json(
        200,
        r#"{"screens":[{"id":"top-volume","name":"Top volume","summary":"s","plan":{"universe":"STOCK","sort":{"fieldName":"VOLUME","dir":"DESC"}}}]}"#,
    )
    .json(200, r#"{"results":[]}"#);
    let c = client(&fake);
    let periods = c.stocks().fundamentals_periods("AAPL").await.unwrap();
    assert_eq!(periods.periods[0].fiscal_year.as_deref(), Some("2026"));
    let screens = c.screener().screens().await.unwrap();
    let plan = screens.screens[0].plan.clone().expect("the plan is kept");
    assert!(plan.filters.is_empty() && plan.sort.is_some());
    c.screener()
        .run(&ScreenerExecuteOptions::new(plan))
        .await
        .unwrap();
    assert!(c.take_decode_issues().is_empty());
}

#[test]
fn index_history_carries_the_smoothed_line_when_there_is_one() {
    let daily: IndexHistoryResponse = decode(&json!({
        "indexId": "ai-sentiment", "days": 180, "smoothingDays": 7,
        "history": [
            {"date": "2026-05-18", "value": 0.14, "smoothed": null},
            {"date": "2026-05-19", "value": 0.09, "smoothed": 0.12},
        ],
    }));
    assert_eq!(daily.smoothing_days, Some(7));
    assert_eq!(daily.history[0].smoothed, None);
    assert_eq!(daily.history[1].smoothed, Some(0.12));
    let weekly: IndexHistoryResponse = decode(
        &json!({"indexId": "fed-sentiment", "smoothingDays": null, "history": [{"value": 0.08}]}),
    );
    assert_eq!(weekly.smoothing_days, None);
    assert_eq!(weekly.history[0].smoothed, None);
}

#[test]
fn a_search_names_the_entities_it_matched() {
    let r: DocumentSearchResponse = decode(&json!({
        "documents": [],
        "matchedEntities": [{"entityType": "ETF", "name": "Vanguard S&P 500 ETF", "ticker": "VOO", "urlSlug": "Vanguard-SP-500-ETF"}],
    }));
    let matched = r.matched_entities.unwrap();
    assert_eq!(matched[0].entity_type.as_deref(), Some("ETF"));
    assert_eq!(matched[0].url_slug.as_deref(), Some("Vanguard-SP-500-ETF"));
    let ticker_page: DocumentSearchResponse = decode(&json!({"documents": []}));
    assert_eq!(ticker_page.matched_entities, None);
    let detail: EntityDetail = decode(&json!({"entity": {"cik": "0001045810"}}));
    assert_eq!(detail.entity.unwrap().cik.as_deref(), Some("0001045810"));
}

#[test]
fn estimates_name_their_eps_basis_and_reported_revenue() {
    let r: AnalystEstimatesResponse = decode(&json!({
        "estimates": [{"periodType": "CURRENT_QUARTER", "epsBasis": "adjusted"}, {"periodType": "CURRENT_YEAR"}],
        "surprises": [{"actualEps": 2.05, "epsBasis": "gaap", "actualRevenue": 114_477_000_000.0}, {"actualRevenue": null}],
    }));
    assert_eq!(r.estimates[0].eps_basis.as_deref(), Some("adjusted"));
    assert_eq!(r.estimates[1].eps_basis, None);
    assert_eq!(r.surprises[0].eps_basis.as_deref(), Some("gaap"));
    assert_eq!(r.surprises[0].actual_revenue, Some(114_477_000_000.0));
    assert_eq!(r.surprises[1].actual_revenue, None);
}

#[test]
fn unknown_fields_are_kept_in_extra_and_round_trip() {
    let body = json!({
        "ticker": "AAPL", "currentPrice": 190.5, "change": 1.0, "changePercent": 0.5,
        "previousClose": 189.5, "volume": 1000, "timestamp": 1700000000000_i64,
        "brandNewField": {"nested": [1, 2]}
    });
    let p: StockPrice = decode(&body);
    assert_eq!(p.extra["brandNewField"]["nested"][1], 2);
    let back = serde_json::to_value(&p).unwrap();
    assert_eq!(back["brandNewField"], body["brandNewField"]);
    assert_eq!(back["currentPrice"], 190.5);
}

#[test]
fn integers_written_as_whole_floats_decode() {
    let body = json!({
        "ticker": "AAPL", "currentPrice": 1, "change": 0, "changePercent": 0,
        "previousClose": 1, "volume": 1, "timestamp": 1700000000000.0
    });
    let p: StockPrice = decode(&body);
    assert_eq!(p.timestamp.unwrap(), 1_700_000_000_000);
    let bad = json!({
        "ticker": "AAPL", "currentPrice": 1, "change": 0, "changePercent": 0,
        "previousClose": 1, "volume": 1, "timestamp": 1.5
    });
    assert_eq!(decode::<StockPrice>(&bad).timestamp, None);
}

#[test]
fn preview_envelope_fields() {
    let body = json!({
        "isPreview": true, "previewReason": "PRO_REQUIRED", "totalCount": 42,
        "sampleCompany": false,
        "upgrade": {"plan": "PRO", "message": "See every row", "url": "https://sentisense.ai/pricing", "sampleTickers": ["TSLA"]},
        "data": ["a"], "newEnvelopeField": true
    });
    let r: PreviewResponse<Vec<String>> = decode(&body);
    assert!(r.is_preview);
    assert_eq!(r.preview_reason.as_deref(), Some("PRO_REQUIRED"));
    assert_eq!(r.total_count, Some(42));
    assert_eq!(r.sample_company, Some(false));
    assert_eq!(r.upgrade.unwrap().sample_tickers, vec!["TSLA".to_owned()]);
    assert_eq!(r.extra["newEnvelopeField"], true);
}

#[tokio::test]
async fn rating_splits_on_rated() {
    let rated = json!({
        "ticker": "AAPL", "kbEntityId": "kb/company/1", "asOf": "2026-11-20", "rated": true, "letter": "B", "flags": [],
        "percentile": 81.2, "composite": 0.31, "ratedCount": 1500,
        "methodologyVersion": "2026.09-v1", "score": 75.0,
        "dimensions": [], "disclaimer": "Not advice."
    });
    let r = client(&serving(&rated)).stocks().rating("AAPL").await;
    match r {
        Ok(StockRatingResponse::Rated(r)) => {
            assert_eq!(r.letter.as_deref().unwrap(), "B");
            assert_eq!(r.rated_count.unwrap(), 1500);
        }
        other => panic!("{other:?}"),
    }
    let not_rated = json!({
        "ticker": "SPY", "kbEntityId": "kb/etf/1", "asOf": "2026-11-20", "rated": false, "reason": "not_rated_today", "flags": [],
        "presentDimensions": ["crowd"], "dimensions": [], "disclaimer": "Not advice."
    });
    let r = client(&serving(&not_rated)).stocks().rating("SPY").await;
    match r {
        Ok(StockRatingResponse::NotRated(r)) => {
            assert_eq!(r.reason.as_deref().unwrap(), "not_rated_today");
            assert_eq!(r.present_dimensions, vec!["crowd".to_owned()]);
        }
        other => panic!("{other:?}"),
    }
}

/// One congressional trade row as the politicians docs show it, with the amount fields given.
fn congress_trade(amount_range: &str, amount_min: Value, amount_max: Value) -> Value {
    json!({
        "politicianName": "Nancy Pelosi", "firstName": "Nancy", "lastName": "Pelosi",
        "chamber": "HOUSE", "party": "Democrat", "state": "CA", "bioguideId": "P000197",
        "ticker": "NVDA", "assetDescription": "NVIDIA Corporation", "assetType": "Stock",
        "transactionType": "PURCHASE", "transactionDate": "2026-03-15",
        "disclosureDate": "2026-03-28", "disclosureDelayDays": 13,
        "amountRange": amount_range, "amountMin": amount_min, "amountMax": amount_max,
        "owner": "Spouse", "urlSlug": "Nancy-Pelosi"
    })
}

/// An open-ended range carries a null `amountMax`, and a filing with no lower bound a null
/// `amountMin`. Either must decode, or one such row fails the whole page.
#[tokio::test]
async fn congress_trades_with_null_amount_bounds() {
    let body = json!({
        "isPreview": false, "previewReason": null, "totalCount": 3,
        "data": [
            congress_trade("$500,001 - $1,000,000", json!(500001), json!(1000000)),
            congress_trade("Over $50,000,000", json!(50000001), Value::Null),
            congress_trade("Undisclosed", Value::Null, Value::Null)
        ]
    });
    let page = client(&serving(&body))
        .politicians()
        .activity(None)
        .await
        .unwrap();
    let rows = &page.data;
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].amount_min, Some(500_001));
    assert_eq!(rows[0].amount_max, Some(1_000_000));
    assert_eq!(rows[1].amount_min, Some(50_000_001));
    assert_eq!(rows[1].amount_max, None);
    assert_eq!(rows[1].amount_range.as_deref().unwrap(), "Over $50,000,000");
    assert_eq!(rows[2].amount_min, None);
    assert_eq!(rows[2].amount_max, None);
    assert!(rows.iter().all(|r| r.extra.is_empty()), "{rows:?}");
}

/// The server sends `averageSentiment` and `reliability` as nullable numbers, and the column
/// behind `reliability` holds nulls. A row carrying either must not fail the page.
#[tokio::test]
async fn documents_with_null_scores() {
    let row = |id: &str, average: Value, reliability: Value| {
        json!({
            "id": id, "url": "https://example.com/a", "source": "NEWS", "sourceName": "Reuters",
            "published": 1_790_000_000, "averageSentiment": average, "reliability": reliability,
            "sentiment": [{"ticker": "AAPL", "name": "Apple Inc.", "entityId": "kb/company/1",
                           "entityType": "COMPANY", "sentiment": "POSITIVE"}]
        })
    };
    let body = json!({
        "documents": [
            row("d1", json!(0.42), json!(0.9)),
            row("d2", json!(-0.1), Value::Null),
            row("d3", Value::Null, Value::Null)
        ],
        "totalCount": 3, "searchTicker": "AAPL", "source": "ALL",
        "startDate": "2026-11-01", "endDate": "2026-11-20"
    });
    let page = client(&serving(&body))
        .documents()
        .by_ticker("AAPL", None)
        .await
        .unwrap();
    let docs = &page.documents;
    assert_eq!(docs.len(), 3);
    assert_eq!(docs[0].average_sentiment, Some(0.42));
    assert_eq!(docs[0].reliability, Some(0.9));
    assert_eq!(docs[1].average_sentiment, Some(-0.1));
    assert_eq!(docs[1].reliability, None);
    assert_eq!(docs[2].average_sentiment, None);
    assert_eq!(docs[2].reliability, None);
    assert!(docs.iter().all(|d| d.extra.is_empty()), "{docs:?}");
}

/// The API never sends `kbEntityId` on a similar-stock row or `timeframe` on a statement
/// period, so neither is typed. Should either arrive, it stays readable in `extra`.
#[tokio::test]
async fn fields_the_api_never_sends_are_not_typed() {
    let body = json!([
        {"symbol": "MSFT", "name": "Microsoft", "price": 410.5, "changePercent": 0.4,
         "kbEntityId": "kb/company/2"}
    ]);
    let rows = client(&serving(&body))
        .stocks()
        .similar("AAPL", None)
        .await
        .unwrap();
    assert_eq!(rows[0].symbol, "MSFT");
    assert_eq!(rows[0].extra["kbEntityId"], "kb-company-2");

    let period: Fundamentals = decode(&json!({"ticker": "AAPL", "timeframe": "quarterly"}));
    assert_eq!(period.ticker, "AAPL");
    assert_eq!(period.extra["timeframe"], "quarterly");
}

#[test]
fn every_fixture_is_used() {
    let dir = format!("{}/tests/fixtures", env!("CARGO_MANIFEST_DIR"));
    let this = fixture("../decode.rs");
    let other = fixture("../documented_fields.rs") + &fixture("../typed_answers.rs");
    for entry in std::fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            this.contains(&name) || other.contains(&name),
            "fixture {name} is not decoded by any test"
        );
    }
}

#[tokio::test]
async fn metric_baselines() {
    let body = fixture_json("metric_baselines.json");
    let r = client(&serving(&body))
        .entity_metrics()
        .baselines("AAPL", "sentiment")
        .await
        .unwrap();
    assert_eq!(r.metric_type.as_deref().unwrap(), "sentiment");
    assert_eq!(r.default_baseline.as_deref().unwrap(), "HISTORICAL_WEEKLY");
    assert_eq!(
        r.show_by_default.unwrap(),
        body["showByDefault"].as_bool().unwrap()
    );
    assert_eq!(
        r.available_baselines.len(),
        body["availableBaselines"].as_array().unwrap().len()
    );
    let hist = &r.baselines["HISTORICAL_WEEKLY"];
    assert_eq!(hist.metric_type.as_deref().unwrap(), "sentiment");
    assert_eq!(hist.baseline_type.as_deref().unwrap(), "HISTORICAL_WEEKLY");
    assert_eq!(hist.peer_group, None);
    assert_eq!(
        hist.last_updated.unwrap(),
        body["baselines"]["HISTORICAL_WEEKLY"]["lastUpdated"]
            .as_i64()
            .unwrap()
    );
    let week = &hist.weekly_data[0];
    let want = &body["baselines"]["HISTORICAL_WEEKLY"]["weeklyData"][0];
    assert_eq!(
        week.week_of.as_deref().unwrap(),
        want["weekOf"].as_str().unwrap()
    );
    assert_eq!(
        week.average_value.unwrap(),
        want["averageValue"].as_f64().unwrap()
    );
    assert_eq!(
        week.data_points.unwrap(),
        want["dataPoints"].as_i64().unwrap()
    );
    assert_eq!(
        week.week_start_timestamp.unwrap(),
        want["weekStartTimestamp"].as_i64().unwrap()
    );
    let day = &week.daily_data[0];
    assert_eq!(day.day_of_week.as_deref().unwrap(), "SATURDAY");
    assert_eq!(
        day.baseline_value.unwrap(),
        want["dailyData"][0]["baselineValue"].as_f64().unwrap()
    );
    assert_eq!(
        day.data_points.unwrap(),
        want["dailyData"][0]["dataPoints"].as_i64().unwrap()
    );
    assert!(day.has_reliable_data.unwrap());
    assert_eq!(day.extra["dayName"], "Saturday");
    assert_eq!(hist.extra["ttlDays"], 30);
    let peer = &r.baselines["PEER_WEEKLY"];
    assert_eq!(peer.baseline_type.as_deref().unwrap(), "PEER_WEEKLY");
    assert_eq!(peer.peer_group.as_deref(), Some("peers"));
}

#[tokio::test]
async fn metric_baselines_empty() {
    let body = fixture_json("metric_baselines_empty.json");
    let r = client(&serving(&body))
        .entity_metrics()
        .baselines("AAPL", "sentisense")
        .await
        .unwrap();
    assert_eq!(r.metric_type.as_deref().unwrap(), "sentisense");
    assert_eq!(r.default_baseline.as_deref().unwrap(), "HISTORICAL_WEEKLY");
    assert!(r.available_baselines.is_empty());
    assert!(r.baselines.is_empty());
    assert!(r.show_by_default.unwrap());
}

#[tokio::test]
async fn metric_mean_by_source() {
    let body = fixture_json("metric_mean_by_source.json");
    let r = client(&serving(&body))
        .entity_metrics()
        .mean_by("AAPL", "sentiment", "source", None)
        .await
        .unwrap();
    assert_eq!(r.len(), body.as_object().unwrap().len());
    assert_eq!(r["News"], body["News"].as_f64().unwrap());
    assert_eq!(r["Hacker News"], body["Hacker News"].as_f64().unwrap());
}

#[tokio::test]
async fn pulse_trending_company_and_preview() {
    let cases = fixture_json("consumer_pulse.json");
    let page = client(&serving(&cases["trending"]))
        .pulse()
        .trending(PulseTrendingOptions::new().kind("company"))
        .await
        .unwrap();
    assert!(page.is_preview);
    assert_eq!(page.preview_reason.as_deref(), Some("NEW_PLAN"));
    assert_eq!(page.withheld_fields, ["rows"]);
    assert!(page.is_withheld("rows"));
    assert_eq!(page.total_count, Some(12));
    assert_eq!(page.upgrade.unwrap().plan.as_deref(), Some("PRO"));
    assert_eq!(page.extra["futureField"], "kept");
    let row = &page.rows[0];
    assert_eq!(row.kind.as_deref(), Some("company"));
    assert_eq!(row.company.as_ref().unwrap().ticker.as_deref(), Some("EX"));
    let attention = row.attention.as_ref().unwrap();
    assert_eq!(
        attention.contributors[0].per_day.as_ref().unwrap().current,
        Some(9.0)
    );
    assert!(attention.anomaly.is_none());
    let spike = &page.rows[1];
    let company = spike.company.as_ref().unwrap();
    assert_eq!(company.listing.as_deref(), Some("XETRA: EXC"));
    assert_eq!(company.ticker, None);
    let attention = spike.attention.as_ref().unwrap();
    assert_eq!(attention.change, Some(60.5));
    assert_eq!(attention.driver_levels["search"], 2);
    let anomaly = attention.anomaly.as_ref().unwrap();
    assert_eq!(anomaly.kind.as_deref(), Some("spike"));
    assert_eq!(anomaly.since.as_deref(), Some("2026-11-30"));
    assert_eq!(anomaly.zscore, Some(3.58));
    assert_eq!(anomaly.drivers, ["mentions"]);
    assert_eq!(
        attention.confidence.as_ref().unwrap().history_days,
        Some(42)
    );
}

#[tokio::test]
async fn pulse_products_entities_and_discoveries() {
    let cases = fixture_json("consumer_pulse.json");
    let products = client(&serving(&cases["stockProducts"]))
        .pulse()
        .stock_products("EX", None)
        .await
        .unwrap();
    assert_eq!(products.sample_company, Some(true));
    assert_eq!(products.window_days, Some(90));
    assert_eq!(products.price_change7d, Some(-0.024));
    assert!(products.withheld_fields.is_empty());
    assert_eq!(products.unpriced_attention[0].url_slug, None);
    let flagged = &products.unpriced_attention[1];
    assert_eq!(flagged.url_slug.as_deref(), Some("Example-Maps"));
    assert_eq!(flagged.flagged_on.as_deref(), Some("2026-11-30"));
    let row = &products.products[0];
    assert_eq!(row.mentions7d, Some(141.0));
    assert_eq!(row.mentions_prior7d, Some(62.0));
    assert_eq!(row.wow, Some(1.2742));
    assert_eq!(row.app_review_count7d, Some(1450));
    assert_eq!(row.app_rating, Some(4.3));
    assert_eq!(row.sentiment, Some(0.1));
    assert_eq!(row.sentiment_delta7d, Some(0.05));
    let entities = client(&serving(&cases["entities"]))
        .pulse()
        .entities(&["Example-App"], None)
        .await
        .unwrap();
    assert_eq!(products.products[1], entities.rows[0]);
    assert_eq!(entities.rows[0].mentions7d, Some(0.0));
    assert_eq!(entities.rows[0].wow, None);
    assert_eq!(entities.rows[0].extra["newField"], "kept");
    assert_eq!(
        entities.rows[2].parent_listing.as_deref(),
        Some("KRX: 000000")
    );
    assert_eq!(entities.meta.as_ref().unwrap().max_ids, Some(10));
    assert!(entities.is_withheld("mentionsDaily"));
    assert!(entities.is_withheld("rows[].mentionsDaily"));
    assert!(!entities.is_withheld("wow"));
    let discoveries = client(&serving(&cases["discoveries"]))
        .pulse()
        .discoveries(None)
        .await
        .unwrap();
    assert_eq!(discoveries.rows[0].state.as_deref(), Some("under_review"));
    assert_eq!(discoveries.rows[0].url_slug, None);
    assert_eq!(
        discoveries.rows[1].grounding_tier.as_deref(),
        Some("Direct")
    );
    assert_eq!(discoveries.rows[1].mention_count, Some(17));
    assert_eq!(discoveries.rows[1].distinct_doc_count, Some(16));
}

#[tokio::test]
async fn pulse_company_previews() {
    let cases = fixture_json("consumer_pulse.json");
    let products = client(&serving(&cases["stockProductsPreview"]))
        .pulse()
        .stock_products("EX", None)
        .await
        .unwrap();
    assert!(products.is_preview && products.is_withheld("mentions_daily"));
    assert_eq!(products.upgrade.unwrap().sample_tickers, ["TSLA", "NFLX"]);
    let social = client(&serving(&cases["companySocialPreview"]))
        .pulse()
        .company_social("EX", None)
        .await
        .unwrap();
    assert!(social.is_preview && social.is_withheld("window"));
    assert_eq!(social.preview_reason.as_deref(), Some("PRO_REQUIRED"));
}

#[tokio::test]
async fn pulse_social_series_and_posts() {
    let cases = fixture_json("consumer_pulse.json");
    let page = client(&serving(&cases["companySocial"]))
        .pulse()
        .company_social("EX", PulseCompanySocialOptions::new().series(true))
        .await
        .unwrap();
    let platform = &page.products[0].platforms[0];
    assert_eq!(
        platform.series.as_ref().unwrap()[0],
        ("2026-12-01".to_owned(), 101.5)
    );
    assert_eq!(platform.change, None);
    assert_eq!(page.products[0].platforms[1].change, Some(0.3));
    let week = page.products[0].official_posts.as_ref().unwrap();
    assert_eq!(week.week_start, Some(1795478400));
    assert_eq!(week.week_end, Some(1796083200));
    assert_eq!(week.change, Some(8.4));
    let top = week.top_post.as_ref().unwrap();
    assert_eq!(top.published_at, Some(1795800000));
    assert_eq!(top.interactions, Some(910000));
    let account = &page.accounts[0];
    assert_eq!(account.handle.as_deref(), Some("example"));
    assert_eq!(account.as_of.as_deref(), Some("2026-11-30"));
    assert_eq!(account.metrics[0].metric.as_deref(), Some("followers"));
    assert_eq!(account.metrics[0].value, Some(37200000.0));
    assert_eq!(account.metrics[0].change, Some(0.4));
    assert_eq!(account.metrics[1].change, None);
    let posts = page.official_posts.unwrap();
    assert_eq!(posts.posts, Some(0));
    assert_eq!(posts.change, None);
    assert!(posts.top_post.is_none());
}

#[tokio::test]
async fn ontology_profile_and_relationships() {
    let cases = fixture_json("consumer_pulse.json");
    let detail = client(&serving(&cases["getEntity"]))
        .ontology()
        .entity("Example-App")
        .await
        .unwrap();
    let entity = detail.entity.unwrap();
    assert_eq!(entity.url_slug.as_deref(), Some("Example-App"));
    assert_eq!(entity.app_id.as_deref(), Some("1234567890"));
    let profile = detail.profile.unwrap();
    assert_eq!(profile.maker.unwrap().ticker.as_deref(), Some("EX"));
    assert_eq!(
        profile.family.unwrap().url_slug.as_deref(),
        Some("Example-Apps")
    );
    let lines = profile.model_lines.unwrap();
    assert_eq!(lines[0].introduced.as_deref(), Some("2025-06"));
    assert_eq!(profile.x_handle.as_deref(), Some("exampleapp"));
    assert!(profile.app_store_url.unwrap().ends_with("id1234567890"));
    assert_eq!(detail.latest_metrics["sentisense_score"], 0.0);
    let relation = detail.related_entities[0].relation.as_ref().unwrap();
    assert_eq!(relation.r#type.as_deref(), Some("PRODUCT_OF"));
    let variant = detail.related_entities[1].relation.as_ref().unwrap();
    let properties = variant.properties.as_ref().unwrap();
    assert_eq!(properties.retired.as_deref(), Some("2026-09"));
}

#[tokio::test]
async fn ontology_person_and_company() {
    let cases = fixture_json("consumer_pulse.json");
    let person = client(&serving(&cases["getEntityPerson"]))
        .ontology()
        .entity("Alex-Example")
        .await
        .unwrap();
    let profile = person.profile.unwrap();
    let roles = profile.roles.unwrap();
    assert_eq!(roles[0].role.as_deref(), Some("CEO"));
    assert_eq!(roles[0].since.as_deref(), Some("2015"));
    assert_eq!(roles[0].until, None);
    assert_eq!(roles[1].until.as_deref(), Some("2009"));
    let founded = &profile.founder_of.unwrap()[0];
    assert_eq!(founded.year.as_deref(), Some("1999"));
    assert_eq!(
        founded.company.as_ref().unwrap().ticker.as_deref(),
        Some("EX")
    );
    let product = person.related_entities[3].relation.as_ref().unwrap();
    let via = product.via.as_ref().unwrap();
    assert_eq!(via.url_slug.as_deref(), Some("Example"));
    let company = client(&serving(&cases["getEntityCompany"]))
        .ontology()
        .entity("Example-Phones")
        .await
        .unwrap();
    let profile = company.profile.unwrap();
    assert_eq!(profile.founded.as_deref(), Some("1969"));
    assert_eq!(profile.headquarters.as_deref(), Some("Montevideo, Uruguay"));
}

#[tokio::test]
async fn filing_preview_and_sample_company() {
    let cases = fixture_json("consumer_pulse.json");
    let preview = client(&serving(&cases["preview"]))
        .stocks()
        .what_changed("EX", None)
        .await
        .unwrap();
    assert!(preview.is_preview);
    assert_eq!(preview.preview_reason.as_deref(), Some("NEW_PLAN"));
    assert_eq!(preview.withheld_fields, ["data[].diff"]);
    assert_eq!(preview.total_count, Some(2));
    assert_eq!(preview.upgrade.unwrap().plan.as_deref(), Some("PRO"));
    assert_eq!(preview.extra["futureField"], "kept");
    assert!(preview.data[0].diff.is_none());
    let sample = client(&serving(&cases["getWhatChanged"]))
        .stocks()
        .what_changed("EX", None)
        .await
        .unwrap();
    assert!(!sample.is_preview);
    assert_eq!(sample.sample_company, Some(true));
    let filing = &sample.data[0];
    assert_eq!(filing.filed_at.as_deref(), Some("2026-12-01"));
    assert!(filing
        .edgar_url
        .as_ref()
        .unwrap()
        .starts_with("https://www.sec.gov/"));
    let diff = filing.diff.as_ref().unwrap();
    assert_eq!(diff.paragraphs_modified, Some(2));
    assert_eq!(diff.changed_ratio, Some(0.2));
    assert_eq!(diff.novelty_ratio, Some(0.1));
    assert_eq!(diff.blocks[0].op.as_deref(), Some("added"));
    assert!(diff.blocks[0].old_excerpt.is_none());
    assert_eq!(diff.blocks[1].similarity, Some(0.6));
    assert_eq!(diff.blocks[1].old_excerpt.as_deref(), Some("Before"));
    assert_eq!(diff.blocks[1].new_excerpt.as_deref(), Some("After"));
    assert!(diff.blocks[2].new_excerpt.is_none());
    assert!(sample.data[1].diff.is_none());
}

#[test]
fn pulse_ontology_and_filings_declare_every_response_key() {
    // A misspelled wire name leaves its key in the nearest `extra` map. Only the two unknown keys the
    // fixture plants may be there, and two the client leaves untyped: an entity's icon, which is
    // always empty, and the id of a related entity, which is not an address.
    fn check<T: serde::de::DeserializeOwned + std::fmt::Debug>(name: &str) {
        let page: T = decode(&fixture_json("consumer_pulse.json")[name]);
        let mut left = common::undeclared(&format!("{page:?}"));
        for known in ["futureField", "newField", "iconUrl", "id"] {
            left.remove(known);
        }
        assert!(left.is_empty(), "{name}: {left:?}");
    }
    check::<PulseTrending>("trending");
    check::<PulseStockProducts>("stockProducts");
    check::<PulseStockProducts>("stockProductsPreview");
    check::<PulseCompanySocial>("companySocial");
    check::<PulseCompanySocial>("companySocialPreview");
    check::<PulseEntities>("entities");
    check::<PulseDiscoveries>("discoveries");
    check::<EntityDetail>("getEntity");
    check::<EntityDetail>("getEntityPerson");
    check::<EntityDetail>("getEntityCompany");
    check::<WhatChanged>("getWhatChanged");
    check::<WhatChanged>("preview");
}
