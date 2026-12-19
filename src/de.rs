//! Consume a complete JSON value before trying its type. This keeps the parser in
//! sync even when an unexpected object or array replaces a scalar.

use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;
use std::collections::HashMap;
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

// Only optional fields and collections can fall back. In particular there is no
// implementation for bare numbers, where a default would invent a measurement.
pub(crate) trait Field: Default {
    fn read(value: Value) -> Self;
}

impl<T: DeserializeOwned> Field for Option<T> {
    fn read(value: Value) -> Self {
        serde_json::from_value(value).ok().flatten()
    }
}

impl<T: DeserializeOwned> Field for Vec<T> {
    fn read(value: Value) -> Self {
        match value {
            Value::Array(items) => items
                .into_iter()
                .filter_map(|v| serde_json::from_value(v).ok())
                .collect(),
            _ => Vec::new(),
        }
    }
}

impl<T: DeserializeOwned> Field for HashMap<String, T> {
    fn read(value: Value) -> Self {
        match value {
            Value::Object(items) => items
                .into_iter()
                .filter_map(|(k, v)| Some((k, serde_json::from_value(v).ok()?)))
                .collect(),
            _ => HashMap::new(),
        }
    }
}

pub(crate) fn field<'de, D: Deserializer<'de>, T: Field>(d: D) -> Result<T, D::Error> {
    Value::deserialize(d).map(T::read)
}

// Accept whole floats like 12.0 in counts and timestamps without rounding fractions.
pub(crate) fn opt_i64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
    Ok(field::<_, Option<Int>>(d)?.map(|i| i.0))
}

// Dropping one bad element would assign later values to the wrong dates or levels.
pub(crate) fn series<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    Ok(field::<_, Option<Vec<T>>>(d)?.unwrap_or_default())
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
