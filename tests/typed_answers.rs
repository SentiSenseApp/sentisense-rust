//! What 1.0 promises about types: every field the API docs list is declared, an entity id has one
//! spelling, a price can be missing, and no name removed in 1.0 is back.
//!
//! `tests/fixtures/typed_answers.json` holds trimmed answers of the API, one per shape.

mod common;

use std::collections::BTreeSet;

use common::{client, client_with, fixture_json, undeclared, FakeTransport};
use sentisense::{types::*, JsonField};
use serde_json::{json, Value};

fn case(name: &str) -> Value {
    fixture_json("typed_answers.json")[name].clone()
}

fn serving(body: &Value) -> FakeTransport {
    let fake = FakeTransport::new();
    fake.json(200, &body.to_string());
    fake
}

/// Keys the API still sends that this version leaves in `extra` on purpose: retired and deprecated
/// ones, second names for a typed value, and a few the API docs do not list.
const LEFT_IN_EXTRA: &[(&str, &[&str])] = &[
    (
        "fundamentals",
        &["dataSource", "sharesOutstanding", "source"],
    ),
    (
        "fundamentalsHistory",
        &["dataSource", "sharesOutstanding", "source"],
    ),
    ("aiSummary", &["fromCache"]),
    ("profile", &["brandColor"]),
    ("consensus", &["updatedAt"]),
    ("consensusHistory", &["observedAt", "source"]),
    (
        "holders",
        &[
            "companyName",
            "filedDate",
            "reportDate",
            "resolvedTicker",
            "ticker",
        ],
    ),
    (
        "activists",
        &[
            "cikCount",
            "comparisonStatus",
            "entitySlug",
            "filerCategory",
        ],
    ),
    ("flows", &["otherNetChange"]),
    ("stories", &["clusterId"]),
    ("breakdown", &["hierarchicalKey", "sourceBreakdown"]),
    ("rated", &["betaNotice"]),
    ("notRated", &["betaNotice"]),
    ("popularEntities", &["iconUrl", "id"]),
    ("stockEntities", &["iconUrl", "id"]),
    ("entity", &["iconUrl", "id"]),
    (
        "metric",
        &[
            "dataPointCount",
            "maxValue",
            "metricType",
            "minValue",
            "percentage",
            "stats",
        ],
    ),
    ("rankedEarnings", &["rankingVersion"]),
];

#[tokio::test]
async fn every_documented_field_is_typed() {
    let mut seen = BTreeSet::new();
    macro_rules! check {
        ($name:literal, $($call:tt)+) => {{
            let fake = serving(&case($name));
            let c = client_with(&fake, |b| b.strict(true));
            let answer = c.$($call)+.await.unwrap_or_else(|e| panic!("{}: {e}", $name));
            let allowed = LEFT_IN_EXTRA.iter().find(|(n, _)| *n == $name).map_or(&[][..], |(_, k)| k);
            let extra: Vec<_> = undeclared(&format!("{answer:?}"))
                .into_iter()
                .filter(|k| !allowed.contains(&k.as_str()))
                .collect();
            assert!(extra.is_empty(), "{}: not typed: {extra:?}", $name);
            assert!(seen.insert($name.to_owned()));
            answer
        }};
    }
    let f = check!("fundamentals", stocks().fundamentals("AAPL", None));
    assert_eq!(f.fiscal_year.as_deref(), Some("2026"));
    assert_eq!(f.revenue, Some(114_477_000_000.0));
    assert!(f.net_income.is_some() && f.eps_diluted.is_some() && f.total_assets.is_some());
    assert!(f.gross_margin.is_some() && f.pe_ratio.is_some() && f.current_price.is_some());
    assert!(f.weighted_average_shares_diluted.unwrap() > 14_000_000_000);
    let h = check!(
        "fundamentalsHistory",
        stocks().fundamentals_history("AAPL", None)
    );
    assert_eq!(
        h.periods[1]
            .pre_ipo_filing
            .as_ref()
            .unwrap()
            .form
            .as_deref(),
        Some("10-Q")
    );
    let p = check!("fundamentalsPeriods", stocks().fundamentals_periods("AAPL"));
    assert_eq!(p.periods[0].period_end_date.as_deref(), Some("2026-09-26"));
    let t = check!("currentFundamentals", stocks().current_fundamentals("AAPL"));
    assert!(t.fetched_at.is_some());
    let p = check!("profile", stocks().profile("AAPL"));
    assert_eq!(p.primary_exchange.as_deref(), Some("XNAS"));
    assert_eq!(p.employees, Some(167_000));
    let p = check!("profileEtf", stocks().profile("SPY"));
    assert_eq!(p.etf_aum, Some(741_447_580_000));
    let s = check!("marketStatus", stocks().market_status());
    assert!(s.timestamp.unwrap() > 1_700_000_000_000);
    let s = check!("aiSummary", stocks().ai_summary("AAPL", None));
    assert_eq!(
        s.sections[&s.section_order[0]].content.as_deref(),
        Some("Example text.")
    );
    assert_eq!(s.moat_rating, Some(7));
    let s = check!("aiSummaryNone", stocks().ai_summary("ABC", None));
    assert_eq!(s.status_reason.as_deref(), Some("No report yet."));
    let c = check!("consensus", analyst().consensus("AAPL"));
    assert_eq!(c.data.unwrap().company_name.as_deref(), Some("Apple Inc."));
    check!(
        "consensusHistory",
        analyst().consensus_history("AAPL", None)
    );
    let e = check!("estimates", analyst().estimates("AAPL"));
    assert_eq!(e.data.unwrap().surprises[0].surprise_flag, None);
    let h = check!("holders", institutional().holders("AAPL", None, None));
    let h = h.data.unwrap();
    assert!(h.shares_outstanding.is_some() && h.institutional_ownership_pct.is_some());
    assert!(h.holders[0].pct_of_class_outstanding.is_some() && h.holders[0].shares.unwrap() > 0);
    let a = check!("activists", institutional().activists("2026-09-30"));
    assert!(a.data[0].ticker.is_some() && a.data[0].filed_date.is_some());
    let f = check!("flows", institutional().flows(None, None));
    assert!(f.data.unwrap().inflows[0].net_shares_change.is_some());
    let i = check!("insights", insights().stock("AAPL", None));
    let i = &i.data[0];
    assert!(i.insight_id.is_some());
    assert_eq!(i.ticker.as_deref(), Some("AAPL"));
    assert_eq!(i.category.as_deref(), Some("TECHNICAL"));
    assert_eq!(i.doc_refs[0].r#type.as_deref(), Some("News"));
    let s = check!("stories", documents().stories(None));
    assert_eq!(s[0].id.as_deref(), Some("example-story"));
    let d = check!(
        "distribution",
        entity_metrics().distribution("AAPL", "mentions", None)
    );
    assert!(d.timestamp.is_some());
    let m = check!("marketMood", market_mood().get(None));
    let market = m.market.unwrap();
    assert!(market.current_score.is_some() && market.signals[0].key.is_some());
    assert!(market.history[0].timestamp.is_some() && !m.sectors.is_empty());
    let window = GetMetricsBreakdownOptions::new(1, 2);
    let b = check!(
        "breakdown",
        stocks().metrics_breakdown("AAPL", "mentions", &window)
    );
    assert_eq!(b.kb_entity_id.as_deref(), Some("kb-company-1"));
    assert_eq!(b.entities[0].entity_id.as_deref(), Some("kb-company-1"));
    assert_eq!(b.entities[0].sample_count, Some(7));
    check!("rated", stocks().rating("AAPL"));
    check!("notRated", stocks().rating("SPY"));
    let t = check!("heatmap", trackers().get("market-heatmap", None));
    let t = t.data.unwrap();
    assert_eq!(t.meta["scope"], "sp500");
    let row = &t.rows[0];
    assert!(row.price.is_some() && row.market_cap.is_some() && row.volume.is_some());
    assert!(row.sentisense_score.is_some() && row.mentions_z.is_some());
    let t = check!(
        "trendingProducts",
        trackers().get("trending-products", None)
    );
    assert!(t.data.unwrap().rows[0].url_slug.is_some());
    let e = check!("popularEntities", ontology().popular_entities());
    assert!(e[0].url_slug.is_some());
    let e = check!("stockEntities", stocks().entities("AAPL"));
    assert!(e[0].display_name.is_some());
    let e = check!("entity", ontology().entity("Jensen-Huang"));
    assert!(e.entity.unwrap().id.unwrap().starts_with("kb-person-"));
    assert!(e.related_entities[0].relation.is_some());
    let e = check!("entitySearch", ontology().search_entities("example", None));
    assert_eq!(e[0].listing.as_deref(), Some("KRX: 005930"));
    let m = check!("metric", entity_metrics().metrics("AAPL", None));
    assert!(m[0].metric_value.as_ref().unwrap().properties.is_empty());
    check!("quote", stocks().quote("AAPL"));
    check!("rankedEarnings", earnings().ranked(None));
    check!("similar", stocks().similar("AAPL", None));
    let all: BTreeSet<String> = fixture_json("typed_answers.json")
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(seen, all);
}

#[tokio::test]
async fn an_entity_id_has_one_spelling_and_both_are_accepted() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    for sent in ["kb/company/1", "kb-company-1"] {
        let rating = json!({"ticker": "AAPL", "kbEntityId": sent, "rated": true,
            "later": [{"entityId": sent, "text": "see kb/company/1", "url": "kb/a/b/c"}]});
        fake.json(200, &rating.to_string());
        let StockRatingResponse::Rated(r) = c.stocks().rating("AAPL").await.unwrap() else {
            panic!("not rated");
        };
        assert_eq!(r.kb_entity_id.as_deref(), Some("kb-company-1"));
        // Untyped fields too. Only a whole value is an id, never a part of one.
        let later = &r.extra["later"][0];
        assert_eq!(later["entityId"], "kb-company-1");
        assert_eq!(later["text"], "see kb/company/1");
        assert_eq!(later["url"], "kb/a/b/c");

        fake.json(200, "[]");
        c.entity_metrics().metrics(sent, None).await.unwrap();
        assert!(fake.last().url.contains("/entity/kb-company-1/metric/"));
        fake.json(200, "{}");
        c.documents().by_entity(sent, None).await.unwrap();
        assert!(fake.last().url.ends_with("/entity/kb-company-1"));
        fake.json(200, "{}");
        c.ontology().entity(sent).await.unwrap();
        assert!(fake.last().url.ends_with("/entities/kb-company-1"));
        fake.json(200, "{}");
        c.pulse().entities(&[sent, "ChatGPT"], None).await.unwrap();
        assert!(fake.last().url.contains("ids=kb-company-1%2CChatGPT"));
    }
}

/// The API docs' "Accounts without market prices" table (without `refPrice`, which the options
/// answers do not carry): each field null, then absent. Strict mode
/// turns anything the types do not allow into an error.
#[tokio::test]
async fn an_account_without_market_prices_gets_none() {
    let fake = FakeTransport::new();
    let c = client_with(&fake, |b| b.strict(true));
    macro_rules! none {
        ($body:tt, [$($field:literal),+], |$c:ident| $call:expr, |$a:ident| [$($value:expr),+ $(,)?]) => {{
            let nulls = json!($body);
            let text = nulls.to_string();
            let mut absent = text.clone();
            $(
                assert!(text.contains(concat!("\"", $field, "\":null")), $field);
                absent = absent.replace(concat!("\"", $field, "\":null,"), "")
                    .replace(concat!(",\"", $field, "\":null"), "")
                    .replace(concat!("\"", $field, "\":null"), "");
            )+
            for body in [text, absent] {
                fake.json(200, &body);
                let $c = &c;
                let $a = $call.await.unwrap_or_else(|e| panic!("{body}: {e}"));
                $(assert!($value.is_none(), "{}: {body}", stringify!($value));)+
            }
        }};
    }
    none!({"ticker":"A","currentPrice":null,"change":null,"changePercent":null,"volume":null,"open":null,
           "dayHigh":null,"dayLow":null,"previousClose":null,"week52High":null,"week52Low":null,
           "movingAverage200Day":null,"extendedHours":{"session":"post","price":null}},
        ["currentPrice","change","changePercent","volume","open","dayHigh","dayLow","previousClose","week52High",
         "week52Low","movingAverage200Day","price"],
        |c| c.stocks().quote("A"),
        |a| [a.current_price, a.change, a.change_percent, a.volume, a.open, a.day_high, a.day_low, a.previous_close,
             a.week52_high, a.week52_low, a.moving_average200_day, a.extended_hours.as_ref().unwrap().price]);
    none!({"ticker":"A","currentPrice":null,"nav":null,"volume":null,"week52High":null,"extendedHours":{"session":"post","change":null,"changePercent":null}},
        ["currentPrice","nav","volume","week52High","change","changePercent"],
        |c| c.etfs().quote("A"),
        |a| [a.current_price, a.nav, a.volume, a.week52_high, a.extended_hours.as_ref().unwrap().change,
             a.extended_hours.as_ref().unwrap().change_percent]);
    none!([{"symbol":"A","price":null,"changePercent":null}], ["price","changePercent"],
        |c| c.stocks().similar("A", None), |a| [a[0].price, a[0].change_percent]);
    none!({"ticker":"A","currentPrice":null}, ["currentPrice"],
        |c| c.stocks().fundamentals("A", None), |a| [a.current_price]);
    none!({"ticker":"A","currentPrice":null}, ["currentPrice"],
        |c| c.stocks().current_fundamentals("A"), |a| [a.current_price]);
    none!({"ticker":"A","periods":[{"ticker":"A","currentPrice":null}]}, ["currentPrice"],
        |c| c.stocks().fundamentals_history("A", None), |a| [a.periods[0].current_price]);
    none!({"ticker":"A","reactions":[{"priorClose":null,"nextClose":null,"movePct":null}]}, ["priorClose","nextClose","movePct"],
        |c| c.earnings().reactions("A"), |a| [a.reactions[0].prior_close, a.reactions[0].next_close, a.reactions[0].move_pct]);
    none!({"data":{"reported":{"rows":[{"ticker":"A","movePct":null,"liveReactionPct":null,"afterHoursReactionPct":null,"importance":null}]}}},
        ["movePct","liveReactionPct","afterHoursReactionPct","importance"],
        |c| c.earnings().ranked(None),
        |a| [row(&a).move_pct, row(&a).live_reaction_pct, row(&a).after_hours_reaction_pct, row(&a).importance]);
    none!({"data":{"beat":{"averageMovePct":null,"fell":null,"rose":null,"flat":null,"fellRate":null},
                   "deviation":{"beatsFellRate":null,"beatsFellRateIsMaterial":null}}},
        ["averageMovePct","fell","rose","flat","fellRate","beatsFellRate","beatsFellRateIsMaterial"],
        |c| c.earnings().statistics(None),
        |a| [beat(&a).average_move_pct, beat(&a).fell, beat(&a).rose, beat(&a).flat, beat(&a).fell_rate,
             deviation(&a).beats_fell_rate, deviation(&a).beats_fell_rate_is_material]);
    none!({"data":{"ticker":"A","currentPrice":null,"strongBuy":null,"buy":null,"hold":null,"sell":null,"strongSell":null}},
        ["currentPrice","strongBuy","buy","hold","sell","strongSell"],
        |c| c.analyst().consensus("A"),
        |a| [a.data.as_ref().unwrap().current_price, a.data.as_ref().unwrap().strong_buy, a.data.as_ref().unwrap().buy,
             a.data.as_ref().unwrap().hold, a.data.as_ref().unwrap().sell, a.data.as_ref().unwrap().strong_sell]);
    none!({"data":{"ticker":"A","history":[{"currentPrice":null,"strongBuy":null}]}}, ["currentPrice","strongBuy"],
        |c| c.analyst().consensus_history("A", None),
        |a| [a.data.as_ref().unwrap().history[0].current_price, a.data.as_ref().unwrap().history[0].strong_buy]);
    none!({"data":{"ticker":"A","moves":[{"movePct":null}]}}, ["movePct"],
        |c| c.analyst().called_it("A", None), |a| [a.data.as_ref().unwrap().moves[0].move_pct]);
    none!({"data":[{"ticker":"A","priceWhenPosted":null}]}, ["priceWhenPosted"],
        |c| c.analyst().calls("a", None), |a| [a.data[0].price_when_posted]);
    none!({"data":{"ticker":"A","coverage":[{"firm":"F","latestNote":{"priceWhenPosted":null}}]}}, ["priceWhenPosted"],
        |c| c.analyst().coverage("A", None),
        |a| [a.data.as_ref().unwrap().coverage[0].latest_note.as_ref().unwrap().price_when_posted]);
    none!({"data":{"inflows":[{"ticker":"A","avgClosePrice":null}]}}, ["avgClosePrice"],
        |c| c.institutional().flows(None, None), |a| [a.data.as_ref().unwrap().inflows[0].avg_close_price]);
    none!({"data":{"ticker":"A","quarters":[{"avgClosePrice":null}]}}, ["avgClosePrice"],
        |c| c.institutional().holders_history("A", None), |a| [a.data.as_ref().unwrap().quarters[0].avg_close_price]);
    none!({"ticker":"A","priceChange7d":null}, ["priceChange7d"],
        |c| c.pulse().stock_products("A", None), |a| [a.price_change7d]);
    none!({"data":{"trackerId":"t","rows":[{"rowId":"r","metrics":[{"label":"Price (7d)","value":null,"trend":null}]}]}}, ["value","trend"],
        |c| c.trackers().get("trending-products", None),
        |a| [a.data.as_ref().unwrap().rows[0].metrics[0].value, a.data.as_ref().unwrap().rows[0].metrics[0].trend]);
}

fn row(a: &PreviewResponse<Option<RankedEarnings>>) -> &RankedReportedEarnings {
    &a.data.as_ref().unwrap().reported.as_ref().unwrap().rows[0]
}
fn beat(a: &PreviewResponse<Option<EarningsStatistics>>) -> &EarningsOutcomeStatistics {
    a.data.as_ref().unwrap().beat.as_ref().unwrap()
}
fn deviation(a: &PreviewResponse<Option<EarningsStatistics>>) -> &EarningsStatisticsDeviation {
    a.data.as_ref().unwrap().deviation.as_ref().unwrap()
}

/// A field read by its wire name stays readable whether or not this version types it.
#[test]
fn json_field_finds_typed_and_untyped_fields() {
    let status: MarketStatus =
        serde_json::from_value(json!({"status":"open","timestamp":5,"later":{"a":1}})).unwrap();
    assert_eq!(status.json_field("timestamp"), Some(json!(5)));
    assert_eq!(status.json_field("later"), Some(json!({"a":1})));
    assert_eq!(status.json_field("absent"), None);
}

/// The names 1.0 removed. A comeback would be a second name for a value that has one.
#[test]
fn removed_names_stay_removed() {
    let source: String = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/types"))
        .unwrap()
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .collect();
    for name in [
        "pub search_ticker:",
        "pub ranking_version:",
        "pub beta_notice:",
        "pub updated_at:",
        "pub observed_at:",
        "pub data_source:",
        "pub hierarchical_key:",
        "pub cluster_id:",
        "InstitutionalFlowsResponse",
        "GetProfileOptions",
        "RatingBase",
        "Deprecated",
        "deprecated",
    ] {
        assert!(!source.contains(name), "{name} is back");
    }
}

fn source_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            source_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// Everything public that can grow is `#[non_exhaustive]`, so growing is not a breaking change.
#[test]
fn public_types_can_grow() {
    let mut all = Vec::new();
    source_files(
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")),
        &mut all,
    );
    for path in all {
        let text = std::fs::read_to_string(&path).unwrap();
        for (i, line) in text.lines().enumerate() {
            let open = line.ends_with('{');
            if !open || !(line.starts_with("pub struct ") || line.starts_with("pub enum ")) {
                continue;
            }
            let lines: Vec<&str> = text.lines().collect();
            let end = i + lines[i..].iter().position(|l| *l == "}").unwrap();
            let public = line.starts_with("pub enum ")
                || lines[i..end]
                    .iter()
                    .any(|l| l.starts_with("    pub ") && !l.contains("pub(crate)"));
            let marked = lines[..i]
                .iter()
                .rev()
                .take_while(|l| {
                    l.starts_with('#')
                        || l.starts_with("///")
                        || l.starts_with(')')
                        || l.starts_with(' ')
                })
                .any(|l| l.contains("non_exhaustive"));
            assert!(!public || marked, "{}: {line}", path.display());
        }
    }
}

/// The public items of `src/`, one line each: types, fields with their wire name, enum variants,
/// functions with their signature, and the calls of the macros that make accessors.
fn public_items() -> BTreeSet<String> {
    let mut items = BTreeSet::new();
    let mut files = Vec::new();
    source_files(
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")),
        &mut files,
    );
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let (mut owner, mut is_enum, mut rename) = (String::new(), false, None);
        let mut variant = String::new();
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if line.starts_with("mod tests") {
                break;
            }
            let t = line.trim();
            if let Some((_, rest)) = t.split_once("rename = \"") {
                rename = Some(rest[..rest.find('"').unwrap()].to_owned());
            }
            if t.starts_with("//") || t.starts_with('#') || t.starts_with("pub(crate)") {
                continue;
            }
            let top = !t.is_empty() && !line.starts_with([' ', '}']);
            // Join what rustfmt spread over several lines.
            let mut item = t.to_owned();
            let long = t.starts_with("pub fn ")
                || t.starts_with("pub async fn ")
                || t.starts_with("pub use ")
                || t.starts_with("pub type ")
                || t.starts_with("pub const ")
                || t.starts_with("headline!(");
            let ends: &[char] = match t.starts_with("pub use ") {
                true => &[';'],
                false => &['{', ';', '}'],
            };
            while long && !item.ends_with(ends) {
                item.push(' ');
                item.push_str(lines.next().unwrap().trim());
            }
            let item = item.replace("( ", "(").replace(", )", ")");
            if top {
                owner = item.trim_end_matches(" {").to_owned();
                is_enum = item.starts_with("pub enum ");
                if item.starts_with("pub ") || item.starts_with("current!(") {
                    items.insert(owner.clone());
                }
            } else if item.starts_with("pub ") {
                let wire = rename.take().map(|w| format!(" = {w}")).unwrap_or_default();
                let item = item.trim_end_matches(['{', ',', ' ']);
                items.insert(format!("{owner}: {item}{wire}"));
            } else if is_enum
                && line.starts_with("        ")
                && item.contains(": ")
                && item.ends_with(',')
            {
                items.insert(format!("{owner}: {variant}.{}", item.trim_end_matches(',')));
            } else if item.starts_with("headline!(")
                || (is_enum && !line.starts_with("     ") && t.starts_with(char::is_uppercase))
            {
                variant = item.trim_end_matches([',', ' ', '{']).to_owned();
                items.insert(format!("{owner}: {variant}"));
            }
        }
    }
    items
}

/// The promise of 1.0, checked: `tests/fixtures/public_api.txt` lists every public item. A line that
/// is gone or changed needs a new major version. A new one is added to the file.
#[test]
fn the_public_api_only_grows() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/public_api.txt");
    let now = public_items();
    if std::env::var_os("UPDATE_PUBLIC_API").is_some() {
        let text: String = now.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(path, text).unwrap();
    }
    let listed: BTreeSet<String> = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let gone: Vec<_> = listed.difference(&now).collect();
    assert!(
        gone.is_empty(),
        "removed or changed since 1.0, which needs a new major version: {gone:#?}"
    );
    let new: Vec<_> = now.difference(&listed).collect();
    assert!(
        new.is_empty(),
        "new: run once with UPDATE_PUBLIC_API=1 to list them: {new:#?}"
    );
}
