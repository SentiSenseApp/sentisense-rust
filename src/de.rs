//! Lenient decoding for integer fields.
//!
//! Counts and epoch timestamps are typed `i64`. A JSON number written with a fractional part
//! of zero (`12.0`) is accepted as the integer it denotes, so a server that serializes a
//! count as a double does not break decoding. A genuinely fractional value is still an error.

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

struct OptI64Visitor;

impl<'de> Visitor<'de> for OptI64Visitor {
    type Value = Option<i64>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an integer or null")
    }

    fn visit_none<E: de::Error>(self) -> Result<Option<i64>, E> {
        Ok(None)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Option<i64>, E> {
        Ok(None)
    }

    fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Option<i64>, D::Error> {
        d.deserialize_any(I64Visitor).map(Some)
    }
}

/// A required integer.
pub(crate) fn i64<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    d.deserialize_any(I64Visitor)
}

/// An optional integer: absent and `null` are both `None`.
pub(crate) fn opt_i64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
    d.deserialize_option(OptI64Visitor)
}

struct Int(i64);

impl<'de> serde::Deserialize<'de> for Int {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(I64Visitor).map(Int)
    }
}

/// A required list of integers.
#[allow(dead_code)]
pub(crate) fn vec_i64<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<i64>, D::Error> {
    let items: Vec<Int> = serde::Deserialize::deserialize(d)?;
    Ok(items.into_iter().map(|i| i.0).collect())
}

/// A required map from a key to an integer.
pub(crate) fn map_i64<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<std::collections::HashMap<String, i64>, D::Error> {
    let items: std::collections::HashMap<String, Int> = serde::Deserialize::deserialize(d)?;
    Ok(items.into_iter().map(|(k, i)| (k, i.0)).collect())
}

/// An optional list of integers: absent and `null` are both `None`.
#[allow(dead_code)]
pub(crate) fn opt_vec_i64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<i64>>, D::Error> {
    let items: Option<Vec<Int>> = serde::Deserialize::deserialize(d)?;
    Ok(items.map(|v| v.into_iter().map(|i| i.0).collect()))
}
