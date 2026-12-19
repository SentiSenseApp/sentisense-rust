mod common;

use common::{client, client_with, FakeTransport};
use sentisense::{types::*, Error, FieldError};
use serde_json::{json, Value};

#[test]
fn price_keeps_zero_and_explains_absence() {
    let price: StockPrice =
        serde_json::from_value(json!({"ticker":"ABC","currentPrice":0})).unwrap();
    assert_eq!(price.current(), Ok(0.0));
    let missing: StockPrice = serde_json::from_value(json!({"ticker":"ABC"})).unwrap();
    assert_eq!(
        missing.current(),
        Err(FieldError::Missing {
            field: "currentPrice"
        })
    );
    let gated: StockQuote = serde_json::from_value(
        json!({"ticker":"ABC","currentPrice":null,"withheldFields":["currentPrice"],"plan":"PRO"}),
    )
    .unwrap();
    assert!(gated.is_withheld("current_price"));
    assert_eq!(
        gated.current(),
        Err(FieldError::Withheld {
            field: "currentPrice",
            plan: "PRO".into()
        })
    );
}

#[tokio::test]
async fn checked_counts_use_the_envelope_not_the_preview_flag() {
    let fake = FakeTransport::new();
    fake.json(200,r#"{"isPreview":true,"upgrade":{"plan":"PLUS"},"withheldFields":["data.strongBuy","data.buy","other.sell"],"data":{"ticker":"ABC","strongBuy":null,"buy":0,"strongSell":4,"targetMedian":12.5,"recommendationMean":1.25}}"#);
    let c = client_with(&fake, |b| b.strict(true));
    let page = c.analyst().consensus("ABC").await.unwrap();
    assert!(page.is_preview);
    for name in ["strongBuy", "strong_buy", "data.strongBuy"] {
        assert!(page.is_withheld(name));
    }
    assert!(!page.is_withheld("other.strongBuy"));
    assert!(!page.is_withheld("data.sell"));
    assert_eq!(
        page.strong_buy(),
        Err(FieldError::Withheld {
            field: "data.strongBuy",
            plan: "PLUS".into()
        })
    );
    assert_eq!(page.data.as_ref().unwrap().buy, Some(0));
    assert_eq!(
        page.buy(),
        Err(FieldError::Withheld {
            field: "data.buy",
            plan: "PLUS".into()
        })
    );
    assert_eq!(page.hold(), Err(FieldError::Missing { field: "data.hold" }));
    assert_eq!(page.sell(), Err(FieldError::Missing { field: "data.sell" }));
    assert_eq!(page.strong_sell(), Ok(4));
    assert_eq!(page.target_median(), Ok(12.5));
    assert_eq!(page.recommendation_mean(), Ok(1.25));
    assert!(c.take_decode_issues().is_empty());
}

#[test]
fn score_and_forward_years_have_independent_reasons() {
    let page:PreviewResponse<Option<StockSentiment>>=serde_json::from_value(json!({"isPreview":null,"withheldFields":["data.sentisenseScore"],"previewReason":"PRO_REQUIRED","data":{"ticker":"ABC"}})).unwrap();
    assert!(!page.is_preview);
    assert_eq!(
        page.sentisense_score(),
        Err(FieldError::Withheld {
            field: "data.sentisenseScore",
            plan: "PRO".into()
        })
    );
    let pe:FundamentalsPe=serde_json::from_value(json!({"ticker":"ABC","withheldFields":["forward.fy1"],"forward":{"fy1":null,"fy2":{"estimateMean":0}}})).unwrap();
    assert!(pe.is_withheld("fy1") && pe.is_withheld("forward.fy1"));
    assert_eq!(
        pe.fy1().unwrap_err(),
        FieldError::Withheld {
            field: "forward.fy1",
            plan: "unspecified".into()
        }
    );
    assert_eq!(pe.fy2().unwrap().estimate_mean, Some(0.0));
    let preview: EarningsSummariesResponse = serde_json::from_value(json!({})).unwrap();
    assert!(!preview.is_preview);
    assert!(preview.withheld_fields.is_empty());
}

#[tokio::test]
async fn hidden_kpis_are_distinct_from_visible_empty_series() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    for body in [
        json!({"data":{"ticker":"ABC","kpis":[]},"withheldFields":["data.kpis"]}),
        json!({"data":{"ticker":"ABC","kpis":null},"withheldFields":["data.kpis"]}),
        json!({"data":{"ticker":"ABC","kpis":[]},"isPreview":true}),
        json!({"data":{"ticker":"ABC"}}),
    ] {
        fake.json(200, &body.to_string());
        assert_eq!(
            c.stocks().kpis("ABC").await.unwrap().data.unwrap().kpis,
            None
        );
    }
    fake.json(200, r#"{"data":{"ticker":"ABC","kpis":[]}}"#);
    assert_eq!(
        c.stocks().kpis("ABC").await.unwrap().data.unwrap().kpis,
        Some(vec![])
    );
    assert!(c.take_decode_issues().is_empty());
}

#[tokio::test]
async fn issues_keep_raw_values_and_original_indices_across_skips() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    fake.json(200,r#"{"data":[null,{"ticker":42},{"ticker":"XYZ","priceTarget":{"invalid":1}},{"ticker":"OK","priceTarget":0}]}"#);
    let page = c.analyst().actions("ABC", None).await.unwrap();
    assert_eq!(page.data.len(), 2);
    assert_eq!(page.data[1].price_target, Some(0.0));
    let issues = c.clone().take_decode_issues();
    let values: Vec<_> = issues
        .iter()
        .map(|x| (x.path.as_str(), x.raw.clone()))
        .collect();
    assert_eq!(
        values,
        vec![
            ("data[0]", Value::Null),
            ("data[1].ticker", json!(42)),
            ("data[1]", json!({"ticker":42})),
            ("data[2].priceTarget", json!({"invalid":1})),
        ]
    );
    assert_eq!(issues[3].expected, "f64");
    assert!(issues
        .iter()
        .all(|x| x.endpoint.ends_with("/ABC/actions") && !x.expected.is_empty()));
    assert!(c.take_decode_issues().is_empty());
}

#[tokio::test]
async fn malformed_root_rows_maps_and_positional_values_are_accounted_for() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    fake.json(
        200,
        r#"[{"ticker":"ABC","currentPrice":false},{"name":"no ticker"},{"ticker":"XYZ"}]"#,
    );
    assert_eq!(c.stocks().prices(&["ABC", "XYZ"]).await.unwrap().len(), 2);
    fake.json(200, r#"{"News":1.5,"X":false}"#);
    assert_eq!(
        c.entity_metrics()
            .mean_by("ABC", "sentiment", "source", None)
            .await
            .unwrap()
            .len(),
        1
    );
    fake.json(
        200,
        r#"{"data":{"ticker":"ABC","scoreSparkline":[1,"oops",3]}}"#,
    );
    let result = c.stocks().sentiment("ABC").await.unwrap();
    assert!(result.data.unwrap().score_sparkline.is_empty());
    let issues = c.take_decode_issues();
    let paths: Vec<_> = issues.iter().map(|x| x.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "[0].currentPrice",
            "[1]",
            "X",
            "data.scoreSparkline[1]",
            "data.scoreSparkline"
        ]
    );
    assert_eq!(issues[4].raw, json!([1, "oops", 3]));
}

#[tokio::test]
async fn strict_returns_first_issue_and_does_not_poison_later_requests() {
    let fake = FakeTransport::new();
    let c = client_with(&fake, |b| b.strict(true));
    fake.json(200, r#"{"data":{"ticker":"ABC","buy":1.5,"sell":"bad"}}"#);
    let err = c.analyst().consensus("ABC").await.unwrap_err();
    assert!(matches!(err, Error::Decode { .. }));
    assert!(err.to_string().contains("data.buy: expected i64"), "{err}");
    fake.json(
        200,
        r#"{"isPreview":null,"data":{"ticker":"ABC","buy":0,"sell":null,"future":"NEW"}}"#,
    );
    let page = c.analyst().consensus("ABC").await.unwrap();
    assert_eq!(page.buy(), Ok(0));
    assert_eq!(page.data.unwrap().extra["future"], "NEW");
    assert_eq!(c.take_decode_issues().len(), 2);
    fake.json(200, r#"{"data":[{"ticker":"ABC"},{}]}"#);
    let err = c.analyst().actions("ABC", None).await.unwrap_err();
    assert!(err.to_string().contains("data[1]"), "{err}");
}

#[test]
fn exact_withheld_path_overrides_placeholders_without_rewriting_counts() {
    for raw in [json!(0), Value::Null, json!(12)] {
        let page: PreviewResponse<Option<AnalystConsensus>> = serde_json::from_value(json!({
            "withheldFields":["data.strongBuy"],"previewReason":"PRO_REQUIRED",
            "data":{"ticker":"ABC","strongBuy":raw}
        }))
        .unwrap();
        assert_eq!(
            page.strong_buy(),
            Err(FieldError::Withheld {
                field: "data.strongBuy",
                plan: "PRO".into()
            })
        );
        assert_eq!(page.data.unwrap().strong_buy, raw.as_i64());
    }
    let visible: PreviewResponse<Option<AnalystConsensus>> = serde_json::from_value(json!({
        "isPreview":true,"withheldFields":["other.strongBuy"],"data":{"ticker":"ABC","strongBuy":0}
    }))
    .unwrap();
    assert_eq!(visible.strong_buy(), Ok(0));
    let pro: PreviewResponse<Option<AnalystConsensus>> = serde_json::from_value(json!({
        "isPreview":false,"data":{"ticker":"ABC","strongBuy":8,"buy":5,"hold":3,"sell":2,"strongSell":1}
    })).unwrap();
    assert_eq!(
        [
            pro.strong_buy(),
            pro.buy(),
            pro.hold(),
            pro.sell(),
            pro.strong_sell()
        ],
        [Ok(8), Ok(5), Ok(3), Ok(2), Ok(1)]
    );
}

#[test]
fn flat_accessors_also_respect_withheld_paths() {
    let price: StockPrice = serde_json::from_value(json!({
        "ticker":"ABC","currentPrice":12,"withheldFields":["currentPrice"]
    }))
    .unwrap();
    assert!(matches!(price.current(), Err(FieldError::Withheld { .. })));
    assert_eq!(price.current_price, Some(12.0));
    let pe: FundamentalsPe = serde_json::from_value(json!({
        "ticker":"ABC","withheldFields":["forward.fy1"],"forward":{"fy1":{"estimateMean":0}}
    }))
    .unwrap();
    assert!(matches!(pe.fy1(), Err(FieldError::Withheld { .. })));
    assert_eq!(pe.forward.unwrap().fy1.unwrap().estimate_mean, Some(0.0));
}

#[tokio::test]
async fn newest_issues_survive_overflow_across_calls_and_clones() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    let other = c.clone();
    for (start, end) in [(0, 256), (256, 260)] {
        let rows: Vec<_> = (start..end)
            .map(|n| json!({"ticker":"ABC","currentPrice":n.to_string()}))
            .collect();
        fake.json(200, &json!(rows).to_string());
        assert_eq!(
            other.stocks().prices(&["ABC"]).await.unwrap().len(),
            end - start
        );
        assert_eq!(c.dropped_decode_issues(), (end - 256) as u64);
    }
    let retained = c.take_decode_issues();
    assert_eq!(retained.len(), 256);
    for (n, issue) in retained.iter().enumerate() {
        assert_eq!(issue.raw, (n + 4).to_string());
        assert!(!issue.raw_truncated);
    }
    assert!(other.take_decode_issues().is_empty());
    assert_eq!(other.dropped_decode_issues(), 4);
    fake.json(200, r#"{"ticker":"ABC","currentPrice":false}"#);
    c.stocks().price("ABC").await.unwrap();
    assert_eq!(other.take_decode_issues().len(), 1);
    assert_eq!(c.dropped_decode_issues(), 4);
}

#[tokio::test]
async fn oversized_batch_preserves_first_strict_error_and_counts_all_evictions() {
    let fake = FakeTransport::new();
    let c = client_with(&fake, |b| b.strict(true));
    fake.json(200, r#"{"ticker":"ABC","currentPrice":false}"#);
    c.stocks().price("ABC").await.unwrap_err();
    fake.json(200, &json!(vec![Value::Null; 300]).to_string());
    let err = c.stocks().prices(&["ABC"]).await.unwrap_err();
    assert!(
        err.to_string().contains("[0]: expected StockPrice"),
        "{err}"
    );
    assert_eq!(c.dropped_decode_issues(), 45);
    let issues = c.take_decode_issues();
    assert_eq!(issues.len(), 256);
    assert_eq!(issues[0].path, "[44]");
    assert_eq!(issues[255].path, "[299]");
}

#[tokio::test]
async fn raw_limit_counts_json_bytes_including_escaping_and_utf8() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    for raw in [
        json!("x".repeat(4094)),
        json!("x".repeat(4095)),
        json!("🌊".repeat(1500)),
        json!({"nested":["\"\\\n".repeat(2100)]}),
    ] {
        let text = raw.to_string();
        fake.json(200, &json!({"ticker":"ABC","currentPrice":raw}).to_string());
        c.stocks().price("ABC").await.unwrap();
        let issues = c.take_decode_issues();
        assert_eq!(issues.len(), 1);
        let issue = &issues[0];
        assert!(issue.raw.to_string().len() <= 4096);
        assert_eq!(issue.raw_truncated, text.len() > 4096);
        if issue.raw_truncated {
            let prefix = issue.raw.as_str().unwrap();
            assert!(prefix.len() > 1000 && text.starts_with(prefix));
        } else {
            assert_eq!(issue.raw, raw);
        }
    }
    assert_eq!(c.dropped_decode_issues(), 0);
}
