//! For each docs response table copied into the fixture, every field the table lists is
//! declared on the matching model, and the model declares no field the table does not list.
//!
//! `tests/fixtures/documented_fields.json` holds a copy of the field names in some of the
//! docs' response tables; today that is the analyst estimates endpoint and the two news signals
//! responses. This
//! test reads the model structs in `src/types/` and fails when a documented field is not
//! declared, when a declared field is not documented (a typed field is a public promise, and
//! an undocumented one is usually a second name for a documented value), or when the list of
//! known gaps below is out of date. Models whose tables are not in the fixture are not checked
//! here. When the docs gain a field, update the fixture, then declare it.
//!
//! A second check gates forward compatibility: every model that decodes a response keeps the
//! fields it does not declare in `extra`.

mod common;

use std::collections::BTreeSet;

use common::fixture_json;

/// The model each documented table is declared by.
const TYPE_FOR_TABLE: &[(&str, &str, &str)] = &[
    (
        "GET /api/v1/analyst/{ticker}/estimates",
        "data",
        "AnalystEstimatesResponse",
    ),
    (
        "GET /api/v1/analyst/{ticker}/estimates",
        "estimates[]",
        "AnalystEstimate",
    ),
    (
        "GET /api/v1/analyst/{ticker}/estimates",
        "surprises[]",
        "AnalystEarningsSurprise",
    ),
    (
        "GET /api/v2/metrics/entity/{entityId}/event-counts",
        "data",
        "EventCounts",
    ),
    (
        "GET /api/v2/metrics/entity/{entityId}/event-counts",
        "categories[]",
        "EventCategory",
    ),
    (
        "GET /api/v2/metrics/entity/{entityId}/event-counts",
        "days[]",
        "EventCountsDay",
    ),
    (
        "GET /api/v2/metrics/entity/{entityId}/headline-scores",
        "data",
        "HeadlineScores",
    ),
    (
        "GET /api/v2/metrics/entity/{entityId}/headline-scores",
        "scores[]",
        "HeadlineScore",
    ),
    (
        "GET /api/v2/metrics/entity/{entityId}/headline-scores",
        "levels[]",
        "HeadlineScoreLevel",
    ),
    (
        "GET /api/v2/metrics/entity/{entityId}/headline-scores",
        "days[]",
        "HeadlineScoresDay",
    ),
    (
        "GET /api/v2/metrics/entity/{entityId}/headline-scores",
        "days[].scores.<key>",
        "HeadlineScoreCounts",
    ),
];

/// Documented fields not declared yet. Callers can still read them from `extra`. Remove a name
/// here when you declare it; the test fails until you do.
const NOT_YET_DECLARED: &[(&str, &str, &str)] = &[(
    "GET /api/v1/analyst/{ticker}/estimates",
    "surprises[]",
    "surpriseFlag",
)];

/// A struct's source in `src/types/`: its body and the attribute lines above it.
fn struct_source(name: &str) -> (String, String) {
    let dir = format!("{}/src/types", env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(dir).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let open = format!("pub struct {name} {{");
        if let Some(start) = text.find(&open) {
            let head_start = text[..start].rfind("\n\n").unwrap_or(0);
            let head = text[head_start..start].to_owned();
            let rest = &text[start + open.len()..];
            let end = rest.find("\n}").expect("struct end");
            return (head, rest[..end].to_owned());
        }
    }
    panic!("struct {name} not found in src/types");
}

fn camel(snake: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for c in snake.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// Wire names of the declared fields, from `rename` attributes or the camelCase of the name.
fn declared_fields(name: &str) -> BTreeSet<String> {
    let (_, body) = struct_source(name);
    let mut fields = BTreeSet::new();
    let mut rename: Option<String> = None;
    let mut attr = String::new();
    for line in body.lines() {
        let t = line.trim();
        if t.starts_with("#[serde(") || !attr.is_empty() {
            attr.push_str(t);
            if t.ends_with(")]") {
                if let Some(i) = attr.find("rename = \"") {
                    let rest = &attr[i + 10..];
                    rename = Some(rest[..rest.find('"').unwrap()].to_owned());
                }
                attr.clear();
            }
            continue;
        }
        if let Some(decl) = t.strip_prefix("pub ") {
            let field = decl.split(':').next().unwrap().trim();
            let field = field.strip_prefix("r#").unwrap_or(field);
            if field != "extra" {
                fields.insert(rename.take().unwrap_or_else(|| camel(field)));
            }
            rename = None;
        }
    }
    fields
}

#[test]
fn documented_fields_are_declared() {
    let fixture = fixture_json("documented_fields.json");
    let endpoints = fixture["endpoints"].as_array().unwrap();
    let mut cases = 0;
    for endpoint in endpoints {
        let ep = endpoint["endpoint"].as_str().unwrap();
        for (table, documented) in endpoint["tables"].as_object().unwrap() {
            cases += 1;
            let ty = TYPE_FOR_TABLE
                .iter()
                .find(|(e, t, _)| *e == ep && t == table)
                .map(|(_, _, ty)| *ty)
                .unwrap_or_else(|| panic!("map {ep} {table} to its model in TYPE_FOR_TABLE"));
            let documented: BTreeSet<String> = documented
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_owned())
                .collect();
            let gaps: BTreeSet<String> = NOT_YET_DECLARED
                .iter()
                .filter(|(e, t, _)| *e == ep && t == table)
                .map(|(_, _, f)| f.to_string())
                .collect();
            let declared = declared_fields(ty);

            let missing: Vec<_> = documented
                .iter()
                .filter(|f| !declared.contains(*f) && !gaps.contains(*f))
                .collect();
            assert!(
                missing.is_empty(),
                "documented on {ep} {table} but not declared on {ty}: {missing:?}"
            );

            let undocumented: Vec<_> = declared
                .iter()
                .filter(|f| !documented.contains(*f))
                .collect();
            assert!(
                undocumented.is_empty(),
                "declared on {ty} but not in the docs table: {undocumented:?}"
            );

            let now_declared: Vec<_> = gaps.iter().filter(|f| declared.contains(*f)).collect();
            assert!(
                now_declared.is_empty(),
                "declared on {ty}: remove from NOT_YET_DECLARED: {now_declared:?}"
            );

            let not_documented: Vec<_> = gaps.iter().filter(|f| !documented.contains(*f)).collect();
            assert!(
                not_documented.is_empty(),
                "NOT_YET_DECLARED lists fields the docs do not: {not_documented:?}"
            );
        }
    }
    assert!(cases > 0, "the fixture lists at least one table");
    for (ep, table, _) in NOT_YET_DECLARED {
        assert!(
            endpoints
                .iter()
                .any(|e| e["endpoint"] == *ep && e["tables"].get(*table).is_some()),
            "known gap {ep} {table} names no table in the fixture"
        );
    }
}

/// Every struct that derives `Deserialize` in `src/types/` and `src/preview.rs` carries the
/// `extra` map, so a field the API adds later never fails decoding and stays readable.
#[test]
fn every_response_model_keeps_unknown_fields() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut files: Vec<_> = std::fs::read_dir(format!("{root}/src/types"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.push(format!("{root}/src/preview.rs").into());
    files.push(format!("{root}/src/error.rs").into());
    let mut checked = 0;
    let mut missing = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let mut derive_deserialize = false;
        for (i, line) in text.lines().enumerate() {
            let t = line.trim();
            if t.starts_with("#[derive(") {
                derive_deserialize = t.contains("Deserialize");
            }
            if let Some(rest) = t.strip_prefix("pub struct ") {
                if derive_deserialize {
                    checked += 1;
                    let body = &text[text.lines().take(i).map(|l| l.len() + 1).sum::<usize>()..];
                    let body = &body[..body.find("\n}").unwrap()];
                    if !body.contains("#[serde(flatten)]")
                        || !body.contains("pub extra: serde_json::Map<String, serde_json::Value>")
                    {
                        missing.push(format!("{}: {}", path.display(), rest));
                    }
                }
                derive_deserialize = false;
            }
        }
    }
    assert!(
        checked > 200,
        "expected to check the models, checked {checked}"
    );
    assert!(
        missing.is_empty(),
        "models without `extra`:\n{}",
        missing.join("\n")
    );
}
