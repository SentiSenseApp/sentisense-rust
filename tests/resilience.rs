//! Exercise each wire field independently, including objects inside arrays.
mod common;

use common::{client, fixture_json, FakeTransport};
use sentisense::types::*;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

fn paths(value: &Value, path: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                out.push((path.to_owned(), key.clone()));
                let escaped = key.replace('~', "~0").replace('/', "~1");
                paths(child, &format!("{path}/{escaped}"), out);
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                paths(item, &format!("{path}/{i}"), out);
            }
        }
        _ => {}
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mutation {
    Null,
    Remove,
    Wrong,
    Withheld,
}
const MUTATIONS: [Mutation; 4] = [
    Mutation::Null,
    Mutation::Remove,
    Mutation::Wrong,
    Mutation::Withheld,
];

fn mutate(obj: &mut serde_json::Map<String, Value>, key: &str, case: Mutation) {
    match case {
        Mutation::Remove => {
            obj.remove(key);
        }
        Mutation::Null | Mutation::Withheld => obj[key] = Value::Null,
        Mutation::Wrong => {
            obj[key] = match obj[key] {
                Value::Bool(_) => json!({"invalid":true}),
                Value::Null => json!([false,{"invalid":true}]),
                _ => json!(false),
            }
        }
    }
}

fn wire_path(parent: &str, key: &str) -> String {
    let mut path = String::new();
    for part in parent.split('/').skip(1).chain([key]) {
        if part.parse::<usize>().is_ok() {
            path.push_str(&format!("[{part}]"));
        } else {
            if !path.is_empty() {
                path.push('.');
            }
            path.push_str(&part.replace("~1", "/").replace("~0", "~"));
        }
    }
    path
}

fn check<T: DeserializeOwned + Serialize>(name: &str, body: &Value) -> usize {
    let decode = |v: &Value| T::deserialize(v).map(|x| serde_json::to_value(x).unwrap());
    let baseline = decode(body).unwrap();
    let mut fields = vec![];
    paths(body, "", &mut fields);
    for (parent, key) in &fields {
        let field = format!("{parent}/{key}");
        for case in MUTATIONS {
            let mut changed = body.clone();
            let obj = changed
                .pointer_mut(parent)
                .unwrap()
                .as_object_mut()
                .unwrap();
            mutate(obj, key, case);
            let wire = wire_path(parent, key);
            if case == Mutation::Withheld && changed.is_object() {
                changed["withheldFields"] = json!([wire]);
            }
            let result = if case == Mutation::Withheld && changed.is_array() {
                // A bare array has no place for metadata. Exercise the same model
                // as the data in a preview envelope for this case.
                let path = format!("data{wire}");
                let page: PreviewResponse<Option<T>> =
                    serde_json::from_value(json!({"data":changed, "withheldFields":[path]}))
                        .unwrap();
                assert!(page.is_withheld(&path));
                Ok(serde_json::to_value(page.data.unwrap()).unwrap())
            } else {
                decode(&changed)
            };
            let mut actual = result.unwrap_or_else(|e| panic!("{name}{field} {case:?}: {e}"));
            if case == Mutation::Withheld && changed.is_object() {
                assert_eq!(
                    actual.as_object_mut().unwrap().remove("withheldFields"),
                    Some(json!([wire])),
                    "{name}{field}"
                );
            }
            // Also catch a strict nested field silently dropping a row or its parent.
            let mut expected = baseline.clone();
            if case == Mutation::Withheld && changed.is_object() {
                // We asserted the injected list above. It replaced any original paths.
                expected.as_object_mut().unwrap().remove("withheldFields");
            }
            for v in [&mut actual, &mut expected] {
                v.pointer_mut(parent)
                    .and_then(Value::as_object_mut)
                    .unwrap_or_else(|| panic!("{name}{field} {case:?}: lost parent"))
                    .remove(key);
            }
            assert!(
                actual == expected,
                "{name}{field} {case:?}: changed siblings"
            );
        }
    }
    fields.len()
}

fn response(name: &str, body: &Value) -> usize {
    type Object<T> = PreviewResponse<Option<T>>;
    type Rows<T> = PreviewResponse<Vec<T>>;
    match name {
        "trending" => check::<PulseTrending>(name, body),
        "stockProducts" | "stockProductsPreview" => check::<PulseStockProducts>(name, body),
        "companySocial" | "companySocialPreview" => check::<PulseCompanySocial>(name, body),
        "entities" => check::<PulseEntities>(name, body),
        "discoveries" => check::<PulseDiscoveries>(name, body),
        "getEntity" | "getEntityPerson" | "getEntityCompany" => check::<EntityDetail>(name, body),
        "getWhatChanged" | "preview" => check::<WhatChanged>(name, body),
        "calendar_list_live" => check::<CalendarListResponse>(name, body),
        "etf_quote_qqq_live" | "etf_quote_spy_live" => check::<EtfQuote>(name, body),
        "holders_history_live" => check::<Object<HoldersHistory>>(name, body),
        "institutional_bonds" => check::<Rows<InstitutionalBondFlow>>(name, body),
        "institutional_options" => check::<Rows<InstitutionalOptionFlow>>(name, body),
        "metric_baselines" | "metric_baselines_empty" => check::<MetricBaselines>(name, body),
        "metric_slices" => check::<Vec<MetricSlice>>(name, body),
        "news_entity_event_counts" | "news_market_event_counts" => {
            check::<Object<EventCounts>>(name, body)
        }
        "news_entity_headline_scores" | "news_market_headline_scores" => {
            check::<Object<HeadlineScores>>(name, body)
        }
        "options_history_live" => check::<Object<OptionsHistory>>(name, body),
        "options_intraday_history" => check::<Object<OptionsIntradayHistory>>(name, body),
        "options_overview_live" => check::<Object<OptionsOverview>>(name, body),
        "options_summary_live"
        | "optionsAllowanceFull"
        | "optionsAllowancePreview"
        | "optionsAllowanceSample"
        | "optionsDelisted"
        | "optionsDelistedUnknownDate"
        | "optionsListed" => check::<Object<OptionsSummary>>(name, body),
        "sentiment_breadth" => check::<SentimentBreadth>(name, body),
        "sentiment_sectors" => check::<SentimentSectors>(name, body),
        "stock_graph_aapl_live" | "stockGraph" => check::<StockGraph>(name, body),
        "quarterly" | "weekly_free_key" | "fund" => check::<FundamentalsPe>(name, body),
        "analystActions" | "analystActionsPreview" | "analystActionsLegacy" => {
            check::<Rows<AnalystAction>>(name, body)
        }
        "institutionDetail" => check::<Object<InstitutionDetail>>(name, body),
        "estimates" | "estimatesLegacy" | "estimatesBrkA" => {
            check::<Object<AnalystEstimatesResponse>>(name, body)
        }
        "earningsSummaries"
        | "earningsSummariesEmpty"
        | "earningsSummariesLegacy"
        | "earningsSummariesBrkA"
        | "earningsSummariesGoog" => check::<EarningsSummariesResponse>(name, body),
        "profileBrkA" | "profileGoog" | "profileAapl" => check::<StockProfile>(name, body),
        "detailedRows" => check::<Vec<StockDetail>>(name, body),
        "fundamentals" => check::<Fundamentals>(name, body),
        "fundamentalsHistory" => check::<FundamentalsHistory>(name, body),
        "fundamentalsPeriods" => check::<FundamentalsPeriodsResponse>(name, body),
        "currentFundamentals" => check::<TtmFundamentals>(name, body),
        "profile" | "profileEtf" => check::<StockProfile>(name, body),
        "marketStatus" => check::<MarketStatus>(name, body),
        "aiSummary" | "aiSummaryNone" => check::<AISummary>(name, body),
        "consensus" => check::<Object<AnalystConsensus>>(name, body),
        "consensusHistory" => check::<Object<AnalystConsensusHistory>>(name, body),
        "holders" => check::<HoldersResponse>(name, body),
        "activists" => check::<Rows<ActivistPosition>>(name, body),
        "flows" => check::<Object<InstitutionalFlows>>(name, body),
        "insights" => check::<Rows<Insight>>(name, body),
        "stories" => check::<Vec<Story>>(name, body),
        "distribution" => check::<MetricDistribution>(name, body),
        "marketMood" => check::<MarketMood>(name, body),
        "breakdown" => check::<MetricsBreakdown>(name, body),
        "rated" => check::<StockRating>(name, body),
        "notRated" => check::<StockNotRated>(name, body),
        "heatmap" | "trendingProducts" => check::<TrackerSnapshotResponse>(name, body),
        "popularEntities" => check::<Vec<Entity>>(name, body),
        "stockEntities" => check::<Vec<StockEntity>>(name, body),
        "entity" => check::<EntityDetail>(name, body),
        "entitySearch" => check::<Vec<EntitySearchResult>>(name, body),
        "metric" => check::<Vec<ServingMetric>>(name, body),
        "quote" => check::<StockQuote>(name, body),
        "rankedEarnings" => check::<Object<RankedEarnings>>(name, body),
        "similar" => check::<Vec<SimilarStock>>(name, body),
        _ => panic!("register the model for {name}"),
    }
}

#[tokio::test]
async fn every_response_field_handles_all_four_mutations() {
    let mut count = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures")).unwrap()
    {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let body = fixture_json(path.file_name().unwrap().to_str().unwrap());
        match name {
            // This is a catalog of names, tested in documented_fields.rs, not an API response.
            "documented_fields" => continue,
            "typed_answers" | "consumer_pulse" | "response_additions" | "share_classes_live"
            | "fundamentals_pe" => {
                for (case, value) in body.as_object().unwrap() {
                    count += response(case, value);
                }
            }
            // This endpoint returns a bare map. Exercise its decoder via the fake transport.
            "metric_mean_by_source" => {
                for key in body.as_object().unwrap().keys() {
                    count += 1;
                    for case in MUTATIONS {
                        let mut changed = body.clone();
                        mutate(changed.as_object_mut().unwrap(), key, case);
                        if case == Mutation::Withheld {
                            let path = format!("data.{key}");
                            let page: PreviewResponse<std::collections::HashMap<String, f64>> =
                                serde_json::from_value(
                                    json!({"withheldFields":[path],"data":changed}),
                                )
                                .unwrap();
                            assert!(page.is_withheld(&path));
                            assert!(!page.data.contains_key(key));
                            assert_eq!(page.data.len() + 1, body.as_object().unwrap().len());
                        }
                        let fake = FakeTransport::new();
                        fake.json(200, &changed.to_string());
                        let result = client(&fake)
                            .entity_metrics()
                            .mean_by("AAPL", "sentiment", "source", None)
                            .await
                            .unwrap();
                        assert!(!result.contains_key(key));
                        assert_eq!(result.len() + 1, body.as_object().unwrap().len());
                    }
                }
            }
            _ => count += response(name, &body),
        }
    }
    eprintln!("{count} fields, {} mutations", count * MUTATIONS.len());
}

#[test]
fn preview_counts_distinguish_unknown_from_zero() {
    let row: AnalystConsensus = serde_json::from_str(
        r#"{"ticker":"ABC","strongBuy":null,"buy":null,"hold":null,"sell":null,"strongSell":null}"#,
    )
    .unwrap();
    assert_eq!(
        [row.strong_buy, row.buy, row.hold, row.sell, row.strong_sell],
        [None; 5]
    );
    let row: AnalystConsensus = serde_json::from_str(r#"{"ticker":"ABC","strongBuy":{"bad":[1]},"sell":false,"hold":0,"buy":2.0,"consensusLabel":"NEW_VALUE","future":[1]}"#).unwrap();
    assert_eq!(
        [row.strong_buy, row.buy, row.hold, row.sell, row.strong_sell],
        [None, Some(2), Some(0), None, None]
    );
    assert_eq!(row.consensus_label.as_deref(), Some("NEW_VALUE"));
    assert_eq!(row.extra["future"], json!([1]));
}

#[tokio::test]
async fn one_missing_identity_does_not_fail_the_answer() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    for (body, path) in [
        (r#"{"currentPrice":5}"#, "$"),
        (r#"{"ticker":null,"currentPrice":5}"#, "ticker"),
        (r#"{"ticker":1,"currentPrice":5}"#, "ticker"),
    ] {
        fake.json(200, body);
        let price = c.stocks().price("ABC").await.unwrap();
        assert_eq!(
            (price.ticker.as_str(), price.current_price),
            ("", Some(5.0))
        );
        let issues = c.take_decode_issues();
        assert_eq!(issues.len(), 1, "{body}");
        assert_eq!(issues[0].path, path);
    }
    for body in [
        r#"{"ticker":"ABC","asOf":"2026-12-22"}"#,
        r#"{"ticker":"ABC","asOf":"2026-12-22","rated":null}"#,
        r#"{"ticker":"ABC","asOf":"2026-12-22","rated":"true"}"#,
    ] {
        fake.json(200, body);
        let rating = c.stocks().rating("ABC").await.unwrap();
        assert!(!rating.is_rated());
        assert_eq!(rating.ticker(), "ABC");
        assert!(!c.take_decode_issues().is_empty(), "{body}");
    }
}

#[test]
fn bad_entries_do_not_shift_positions_or_erase_other_rows() {
    let day: EventCountsDay = serde_json::from_value(json!({
        "categories":{"valid":0,"wrong":false,"missing":null,"whole":3.0}
    }))
    .unwrap();
    assert_eq!(day.categories.len(), 2);
    assert_eq!(day.categories["valid"], 0);
    assert_eq!(day.categories["whole"], 3);
    let counts: HeadlineScoreCounts =
        serde_json::from_value(json!({"levels":[1,null,3],"rated":4})).unwrap();
    assert!(counts.levels.is_empty());
    assert_eq!(counts.rated, Some(4));
    let page: PreviewResponse<Vec<AnalystAction>> = serde_json::from_value(json!({
        "data":[{"ticker":"ABC","firm":[]},null,{"ticker":"XYZ","firm":"Example"}]
    }))
    .unwrap();
    assert_eq!(page.data.len(), 2);
    assert_eq!(page.data[0].firm, None);
    assert_eq!(page.data[1].firm.as_deref(), Some("Example"));
}

#[test]
fn empty_and_mistyped_collections_decode_as_empty() {
    for value in [json!({}), json!({"data":null}), json!({"data":false})] {
        let page: PreviewResponse<Vec<AnalystAction>> =
            serde_json::from_value(value.clone()).unwrap();
        assert!(page.data.is_empty());
        let page: PreviewResponse<Option<AnalystConsensus>> =
            serde_json::from_value(value).unwrap();
        assert!(page.data.is_none());
    }
    for value in [
        json!({}),
        json!({"categories":null}),
        json!({"categories":[]}),
    ] {
        let day: EventCountsDay = serde_json::from_value(value).unwrap();
        assert!(day.categories.is_empty());
    }
}
