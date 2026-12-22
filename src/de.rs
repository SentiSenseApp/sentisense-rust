//! Consume a complete JSON value before trying its type. This keeps the parser in
//! sync even when an unexpected object or array replaces a scalar.

use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::fmt;

use serde::de::{self, Deserializer, Visitor};

struct I64Visitor;

impl<'de> Visitor<'de> for I64Visitor {
    type Value = i64;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an integer")
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<i64, E> {
        Ok(v)
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<i64, E> {
        i64::try_from(v).map_err(|_| E::custom(format!("integer {v} is out of range for i64")))
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<i64, E> {
        // 2^63 as f64; anything at or beyond it does not fit.
        const LIMIT: f64 = 9_223_372_036_854_775_808.0;
        if v.is_finite() && v.fract() == 0.0 && (-LIMIT..LIMIT).contains(&v) {
            Ok(v as i64)
        } else {
            Err(E::invalid_type(de::Unexpected::Float(v), &self))
        }
    }
}

struct Int(i64);

impl<'de> serde::Deserialize<'de> for Int {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(I64Visitor).map(Int)
    }
}

/// A value the client could not decode, including a skipped collection entry.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct DecodeIssue {
    /// Request path, useful when sharing a client.
    pub endpoint: String,
    /// Wire field path, with zero-based array indices.
    pub path: String,
    /// Original value up to 4,096 bytes of compact JSON. Larger values become
    /// a string containing a prefix of the JSON text. May contain sensitive data.
    pub raw: Value,
    /// True when `raw` is a text prefix instead of the original value.
    pub raw_truncated: bool,
    /// Expected type or shape.
    pub expected: String,
}

const MAX_ISSUES: usize = 256;
const RAW_BYTES: usize = 4096;

fn bounded_raw(value: &Value) -> (Value, bool) {
    // Serialize into a fixed buffer so a large discarded row is never copied in full.
    let mut buf = [0; RAW_BYTES];
    let mut out = &mut buf[..];
    if serde_json::to_writer(&mut out, value).is_ok() {
        return (value.clone(), false);
    }
    let used = RAW_BYTES - out.len();
    let bytes = &buf[..used];
    let text = std::str::from_utf8(bytes)
        .unwrap_or_else(|e| std::str::from_utf8(&bytes[..e.valid_up_to()]).unwrap());
    // The prefix becomes a JSON string. Budget for its quotes and re-escaping.
    let mut remaining = RAW_BYTES - 2;
    let prefix: String = text
        .chars()
        .take_while(|c| {
            let cost = c.len_utf8() + usize::from(matches!(c, '"' | '\\'));
            if cost > remaining {
                return false;
            }
            remaining -= cost;
            true
        })
        .collect();
    (Value::String(prefix), true)
}

#[derive(Default)]
pub(crate) struct IssueQueue {
    pub(crate) retained: VecDeque<DecodeIssue>,
    pub(crate) dropped: u64,
}

impl IssueQueue {
    fn push(&mut self, issue: DecodeIssue) {
        if self.retained.len() == MAX_ISSUES {
            self.retained.pop_front();
            self.dropped = self.dropped.saturating_add(1);
        }
        self.retained.push_back(issue);
    }

    pub(crate) fn append(&mut self, endpoint: &str, batch: Self) {
        self.dropped = self.dropped.saturating_add(batch.dropped);
        for mut issue in batch.retained {
            issue.endpoint = endpoint.to_owned();
            self.push(issue);
        }
    }
}

#[derive(Default)]
struct Trace {
    path: String,
    issues: IssueQueue,
    // Strict mode must report the first issue even when it has been evicted.
    first: Option<String>,
}

// Serde field hooks have no context argument. Scope the trace strictly to one
// synchronous decode, never across an await. Restore it even on unwind.
thread_local! {
    static TRACE: std::cell::RefCell<Option<Trace>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn capture<T>(f: impl FnOnce() -> T) -> (T, IssueQueue, Option<String>) {
    struct Restore(Option<Trace>);
    impl Drop for Restore {
        fn drop(&mut self) {
            TRACE.set(self.0.take());
        }
    }
    let _guard = Restore(TRACE.replace(Some(Trace::default())));
    let result = f();
    let trace = TRACE.take().unwrap();
    (result, trace.issues, trace.first)
}

fn at<T>(key: &str, f: impl FnOnce() -> T) -> T {
    let len = TRACE.with_borrow_mut(|trace| {
        let trace = trace.as_mut()?;
        let len = trace.path.len();
        if len > 0 && !key.starts_with('[') {
            trace.path.push('.');
        }
        trace.path.push_str(key);
        Some(len)
    });
    let result = f();
    if let Some(len) = len {
        TRACE.with_borrow_mut(|t| t.as_mut().unwrap().path.truncate(len));
    }
    result
}

pub(crate) fn issue(raw: &Value, expected: &str) {
    TRACE.with_borrow_mut(|trace| {
        if let Some(trace) = trace {
            let path = if trace.path.is_empty() {
                "$"
            } else {
                &trace.path
            };
            trace
                .first
                .get_or_insert_with(|| format!("{path}: expected {expected}"));
            let (raw, raw_truncated) = bounded_raw(raw);
            trace.issues.push(DecodeIssue {
                endpoint: String::new(),
                path: path.to_owned(),
                raw,
                raw_truncated,
                expected: expected.to_owned(),
            });
        }
    });
}

// Expose the actual wire key to each derived field decoder, including renamed
// fields. Raw JSON and unknown values still use serde_json's own deserializer.
struct Object<'a>(std::iter::Peekable<serde_json::map::Iter<'a>>);

impl<'a> de::MapAccess<'a> for Object<'a> {
    type Error = serde_json::Error;

    fn next_key_seed<K: de::DeserializeSeed<'a>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        self.0
            .peek()
            .map(|(k, _)| seed.deserialize(de::value::BorrowedStrDeserializer::new(k)))
            .transpose()
    }

    fn next_value_seed<V: de::DeserializeSeed<'a>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let (key, raw) = self.0.next().expect("key precedes value");
        at(key, || {
            seed.deserialize(raw).inspect_err(|e| {
                // Required identity fields bypass the optional field hooks.
                if let Some((_, expected)) = e.to_string().rsplit_once("expected ") {
                    issue(raw, expected);
                }
            })
        })
    }
}

/// `kb-person-65` from the older `kb/person/65`; `None` for anything else.
pub(crate) fn dashed_id(value: &str) -> Option<String> {
    let mut parts = value.strip_prefix("kb/")?.split('/');
    let (kind, key) = (parts.next()?, parts.next()?);
    let word = |s: &str| !s.is_empty() && !s.contains(char::is_whitespace);
    (parts.next().is_none() && word(kind) && word(key)).then(|| format!("kb-{kind}-{key}"))
}

/// Give every entity id in a response its one spelling, so an answer reads the same whichever
/// spelling the API sent.
pub(crate) fn unify_ids(value: &mut Value) {
    match value {
        Value::String(s) => {
            if let Some(id) = dashed_id(s) {
                *s = id;
            }
        }
        Value::Array(items) => items.iter_mut().for_each(unify_ids),
        Value::Object(map) => map.values_mut().for_each(unify_ids),
        _ => {}
    }
}

pub(crate) fn model<T: DeserializeOwned>(value: &Value) -> serde_json::Result<T> {
    match value {
        Value::Object(map) => T::deserialize(de::value::MapAccessDeserializer::new(Object(
            map.iter().peekable(),
        ))),
        _ => T::deserialize(value),
    }
}

fn item<T: DeserializeOwned>(value: &Value) -> Option<T> {
    model(value)
        .inspect_err(|_| {
            let ty = std::any::type_name::<T>();
            let name = if ty.contains('<') {
                ty
            } else {
                ty.rsplit("::").next().unwrap()
            };
            issue(value, if name == "Int" { "i64" } else { name });
        })
        .ok()
}

pub(crate) trait Field: Default {
    fn read(value: Value) -> Self;
}

impl<T: DeserializeOwned> Field for Option<T> {
    fn read(value: Value) -> Self {
        if value.is_null() {
            None
        } else {
            item(&value)
        }
    }
}

impl Field for bool {
    fn read(value: Value) -> Self {
        Option::<bool>::read(value).unwrap_or(false)
    }
}

impl<T: DeserializeOwned> Field for Vec<T> {
    fn read(value: Value) -> Self {
        match value {
            Value::Array(items) => items
                .iter()
                .enumerate()
                .filter_map(|(i, v)| at(&format!("[{i}]"), || item(v)))
                .collect(),
            Value::Null => Vec::new(),
            other => {
                issue(&other, "array");
                Vec::new()
            }
        }
    }
}

impl<T: DeserializeOwned> Field for HashMap<String, T> {
    fn read(value: Value) -> Self {
        match value {
            Value::Object(items) => items
                .into_iter()
                .filter_map(|(k, v)| at(&k, || item(&v)).map(|v| (k, v)))
                .collect(),
            Value::Null => HashMap::new(),
            other => {
                issue(&other, "object");
                HashMap::new()
            }
        }
    }
}

pub(crate) fn field<'de, D: Deserializer<'de>, T: Field>(d: D) -> Result<T, D::Error> {
    Value::deserialize(d).map(T::read)
}

pub(crate) fn optional_list<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    d: D,
) -> Result<Option<Vec<T>>, D::Error> {
    let value = Value::deserialize(d)?;
    let visible = value.is_array();
    let rows = Vec::read(value);
    Ok(visible.then_some(rows))
}

/// A JSON object whose keys are not fixed. Null reads as empty.
pub(crate) fn object<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<serde_json::Map<String, Value>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Object(map) => map,
        Value::Null => serde_json::Map::new(),
        other => {
            issue(&other, "object");
            serde_json::Map::new()
        }
    })
}

/// The text a record is known by. The API always sends one; if it ever does not, the field is
/// empty and an issue is recorded, so one null cannot fail a whole answer.
pub(crate) fn identity<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let value = Value::deserialize(d)?;
    if value.is_null() {
        issue(&value, "String");
    }
    Ok(Option::read(value).unwrap_or_default())
}

/// The same for a record that lacks the key. The issue names the record.
pub(crate) fn missing_identity() -> String {
    issue(&Value::Null, "a record with its identifying field");
    String::new()
}

pub(crate) fn opt_i64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
    Ok(field::<_, Option<Int>>(d)?.map(|i| i.0))
}

// Dropping one bad element would assign later values to the wrong dates or levels.
pub(crate) fn series<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    let value = Value::deserialize(d)?;
    let Some(values) = value.as_array() else {
        return Ok(Vec::read(value));
    };
    let rows: Vec<T> = values
        .iter()
        .enumerate()
        .filter_map(|(i, v)| at(&format!("[{i}]"), || item(v)))
        .collect();
    if rows.len() != values.len() {
        issue(&value, "complete positional series");
        return Ok(Vec::new());
    }
    Ok(rows)
}

pub(crate) fn vec_i64<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<i64>, D::Error> {
    Ok(series::<_, Int>(d)?.into_iter().map(|i| i.0).collect())
}

pub(crate) fn map_i64<'de, D: Deserializer<'de>>(d: D) -> Result<HashMap<String, i64>, D::Error> {
    Ok(field::<_, HashMap<String, Int>>(d)?
        .into_iter()
        .map(|(k, i)| (k, i.0))
        .collect())
}

#[derive(Deserialize)]
#[serde(transparent, bound(deserialize = "T: DeserializeOwned"))]
pub(crate) struct ResponseMap<T>(#[serde(deserialize_with = "field")] pub HashMap<String, T>);

#[derive(Deserialize)]
#[serde(transparent, bound(deserialize = "T: DeserializeOwned"))]
pub(crate) struct ResponseList<T>(#[serde(deserialize_with = "field")] pub Vec<T>);
