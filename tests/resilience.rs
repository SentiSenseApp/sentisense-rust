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

fn check<T: DeserializeOwned + Serialize>(name: &str, body: &Value, identities: &[&str]) -> usize {
    let decode = |v: &Value| T::deserialize(v).map(|x| serde_json::to_value(x).unwrap());
    let baseline = decode(body).unwrap();
    let mut fields = vec![];
    paths(body, "", &mut fields);
    for (parent, key) in &fields {
        let field = format!("{parent}/{key}");
        let pattern = field
            .split('/')
            .map(|s| if s.parse::<usize>().is_ok() { "*" } else { s })
            .collect::<Vec<_>>()
            .join("/");
        let required = identities.contains(&pattern.as_str());
        for remove in [false, true] {
            let mut changed = body.clone();
            let obj = changed
                .pointer_mut(parent)
                .unwrap()
                .as_object_mut()
                .unwrap();
            if remove {
                obj.remove(key);
            } else {
                obj.insert(key.clone(), Value::Null);
            }
            let result = decode(&changed);
            if required {
                // An invalid identity rejects its own object. A containing list can
                // still return its other rows, and an optional object can be None.
                if parent.is_empty() {
                    assert!(result.is_err(), "{name}{field} accepted a missing identity");
                } else if let Ok(actual) = result {
                    let (container, index) = parent.rsplit_once('/').unwrap();
                    if index.parse::<usize>().is_ok() {
                        let rows =
                            |v: &Value| v.pointer(container).unwrap().as_array().unwrap().len();
                        assert_eq!(rows(&actual) + 1, rows(&baseline), "{name}{field}");
                    } else {
                        assert!(
                            actual.pointer(parent).is_none_or(Value::is_null),
                            "{name}{field}"
                        );
                    }
                }
                continue;
            }
            let mut actual =
                result.unwrap_or_else(|e| panic!("{name}{field} remove={remove}: {e}"));
            // Also catch a strict nested field silently dropping a row or its parent.
            let mut expected = baseline.clone();
            for v in [&mut actual, &mut expected] {
                v.pointer_mut(parent)
                    .and_then(Value::as_object_mut)
                    .unwrap_or_else(|| panic!("{name}{field} remove={remove}: lost parent"))
                    .remove(key);
            }
            assert!(
                actual == expected,
                "{name}{field} remove={remove}: changed siblings"
            );
        }
    }
    fields.len()
}

fn response(name: &str, body: &Value) -> usize {
    type Object<T> = PreviewResponse<Option<T>>;
    type Rows<T> = PreviewResponse<Vec<T>>;
    let graph = &["/ticker", "/nodes/*/slug"];
    match name {
        "calendar_list_live" => check::<CalendarListResponse>(name, body, &[]),
        "etf_quote_qqq_live" | "etf_quote_spy_live" => check::<EtfQuote>(name, body, &["/ticker"]),
        "holders_history_live" => check::<Object<HoldersHistory>>(name, body, &["/data/ticker"]),
        "institutional_bonds" => {
            check::<Rows<InstitutionalBondFlow>>(name, body, &["/data/*/baseTicker"])
        }
        "institutional_options" => {
            check::<Rows<InstitutionalOptionFlow>>(name, body, &["/data/*/ticker"])
        }
        "metric_baselines" | "metric_baselines_empty" => check::<MetricBaselines>(name, body, &[]),
        "metric_slices" => check::<Vec<MetricSlice>>(name, body, &[]),
        "news_entity_event_counts" | "news_market_event_counts" => {
            check::<Object<EventCounts>>(name, body, &[])
        }
        "news_entity_headline_scores" | "news_market_headline_scores" => {
            check::<Object<HeadlineScores>>(name, body, &[])
        }
        "options_history_live" => check::<Object<OptionsHistory>>(name, body, &[]),
        "options_intraday_history" => {
            check::<Object<OptionsIntradayHistory>>(name, body, &["/data/ticker"])
        }
        "options_overview_live" => check::<Object<OptionsOverview>>(name, body, &[]),
        "options_summary_live"
        | "optionsAllowanceFull"
        | "optionsAllowancePreview"
        | "optionsAllowanceSample"
        | "optionsDelisted"
        | "optionsDelistedUnknownDate"
        | "optionsListed" => check::<Object<OptionsSummary>>(name, body, &[]),
        "sentiment_breadth" => check::<SentimentBreadth>(name, body, &[]),
        "sentiment_sectors" => check::<SentimentSectors>(name, body, &[]),
        "stock_graph_aapl_live" | "stockGraph" => check::<StockGraph>(name, body, graph),
        "quarterly" | "weekly_free_key" | "fund" => {
            check::<FundamentalsPe>(name, body, &["/ticker"])
        }
        "analystActions" | "analystActionsPreview" | "analystActionsLegacy" => {
            check::<Rows<AnalystAction>>(name, body, &["/data/*/ticker"])
        }
        "institutionDetail" => check::<Object<InstitutionDetail>>(name, body, &[]),
        "estimates" | "estimatesLegacy" | "estimatesBrkA" => {
            check::<Object<AnalystEstimatesResponse>>(name, body, &[])
        }
        "earningsSummaries"
        | "earningsSummariesEmpty"
        | "earningsSummariesLegacy"
        | "earningsSummariesBrkA"
        | "earningsSummariesGoog" => check::<EarningsSummariesResponse>(name, body, &[]),
        "profileBrkA" | "profileGoog" | "profileAapl" => {
            check::<StockProfile>(name, body, &["/ticker", "/shareClasses/*/ticker"])
        }
        "detailedRows" => {
            check::<Vec<StockDetail>>(name, body, &["/*/ticker", "/*/shareClasses/*/ticker"])
        }
        _ => panic!("register the model for {name}"),
    }
}

#[tokio::test]
async fn every_response_field_survives_null_and_omission() {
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
            "response_additions" | "share_classes_live" | "fundamentals_pe" => {
                for (case, value) in body.as_object().unwrap() {
                    count += response(case, value);
                }
            }
            // This endpoint returns a bare map. Exercise its decoder via the fake transport.
            "metric_mean_by_source" => {
                for key in body.as_object().unwrap().keys() {
                    count += 1;
                    for remove in [false, true] {
                        let mut changed = body.clone();
                        if remove {
                            changed.as_object_mut().unwrap().remove(key);
                        } else {
                            changed[key] = Value::Null;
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
    eprintln!("{count} fields, {} mutations", count * 2);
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

#[test]
fn strict_identity_and_discriminator() {
    for value in [json!({}), json!({"ticker":null}), json!({"ticker":1})] {
        assert!(serde_json::from_value::<StockPrice>(value).is_err());
    }
    for value in [
        json!({"ticker":"ABC"}),
        json!({"ticker":"ABC","rated":null}),
        json!({"ticker":"ABC","rated":"true"}),
    ] {
        assert!(serde_json::from_value::<StockRatingResponse>(value).is_err());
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
