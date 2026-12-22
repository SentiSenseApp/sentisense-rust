//! Path and query building shared by the resources.

use serde::Serialize;

use crate::error::{Error, Result};

/// Fill each `{}` in `template` with the next argument, percent-encoded as one path segment.
///
/// A path argument must fill its own segment: an empty value would leave the segment blank,
/// and a standalone `"."` or `".."` is removed by URL normalization, which sends the request
/// to a different route. Those are refused before any request is made.
pub(crate) fn path(template: &str, args: &[(&str, &str)]) -> Result<String> {
    let mut out = String::with_capacity(template.len() + 16);
    let mut args = args.iter();
    let mut rest = template;
    while let Some(i) = rest.find("{}") {
        out.push_str(&rest[..i]);
        let (name, value) = args
            .next()
            .ok_or_else(|| Error::InvalidRequest("path template is missing an argument".into()))?;
        if value.trim().is_empty() || *value == "." || *value == ".." {
            return Err(Error::InvalidRequest(format!(
                "{name} must not be empty, \".\" or \"..\" (got {value:?})"
            )));
        }
        // An entity id is accepted in both spellings; `kb/person/65` would not survive a path.
        let id = crate::de::dashed_id(value);
        out.push_str(&encode_component(id.as_deref().unwrap_or(value)));
        rest = &rest[i + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Percent-encode like JavaScript's `encodeURIComponent`: everything but
/// `A-Z a-z 0-9 - _ . ! ~ * ' ( )` is escaped as UTF-8 bytes.
pub(crate) fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if keep {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Query parameters in the order they are added.
#[derive(Debug, Default)]
pub(crate) struct Query(Vec<(String, String)>);

impl Query {
    pub(crate) fn new() -> Self {
        Query(Vec::new())
    }

    pub(crate) fn push(&mut self, key: &str, value: impl Into<String>) -> &mut Self {
        self.0.push((key.to_owned(), value.into()));
        self
    }

    pub(crate) fn push_opt(&mut self, key: &str, value: Option<impl ToString>) -> &mut Self {
        if let Some(v) = value {
            self.0.push((key.to_owned(), v.to_string()));
        }
        self
    }

    /// Join a list with commas, as the API expects for `tickers`.
    pub(crate) fn push_list<S: AsRef<str>>(&mut self, key: &str, values: &[S]) -> &mut Self {
        let joined: Vec<String> = values
            .iter()
            .map(|v| crate::de::dashed_id(v.as_ref()).unwrap_or_else(|| v.as_ref().to_owned()))
            .collect();
        self.0.push((key.to_owned(), joined.join(",")));
        self
    }

    /// Add every set field of an options struct, under its wire name. Unset fields are left
    /// out; a list is sent comma-joined, and an empty list is left out.
    pub(crate) fn push_options<T: Serialize>(&mut self, options: Option<&T>) -> Result<&mut Self> {
        self.push_options_except(options, &[])
    }

    pub(crate) fn push_options_except<T: Serialize>(
        &mut self,
        options: Option<&T>,
        skip: &[&str],
    ) -> Result<&mut Self> {
        let Some(options) = options else {
            return Ok(self);
        };
        let value = serde_json::to_value(options)
            .map_err(|e| Error::InvalidRequest(format!("could not encode the options: {e}")))?;
        if let serde_json::Value::Object(map) = value {
            for (key, value) in map {
                if skip.contains(&key.as_str()) {
                    continue;
                }
                if let Some(text) = query_value(&value) {
                    self.0.push((key, text));
                }
            }
        }
        Ok(self)
    }

    pub(crate) fn pairs(&self) -> &[(String, String)] {
        &self.0
    }
}

fn query_value(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Null => None,
        serde_json::Value::Bool(b) => Some(b.to_string()),
        serde_json::Value::Number(n) => Some(number_text(n)),
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Array(items) => {
            let parts: Vec<String> = items.iter().filter_map(query_value).collect();
            if parts.is_empty() {
                None
            } else {
                Some(parts.join(","))
            }
        }
        serde_json::Value::Object(_) => Some(value.to_string()),
    }
}

/// Integers as integers, and whole floats without a trailing `.0` (`10.0` is sent as `10`).
fn number_text(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        i.to_string()
    } else if let Some(u) = n.as_u64() {
        u.to_string()
    } else {
        n.as_f64().map(|f| f.to_string()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_like_encode_uri_component() {
        assert_eq!(encode_component("BRK.B"), "BRK.B");
        assert_eq!(encode_component("BRK/B"), "BRK%2FB");
        assert_eq!(encode_component("a b&c=d?e#f"), "a%20b%26c%3Dd%3Fe%23f");
        assert_eq!(
            encode_component("Nancy-Pelosi_(x)!~*'"),
            "Nancy-Pelosi_(x)!~*'"
        );
        assert_eq!(encode_component("é"), "%C3%A9");
        assert_eq!(encode_component("%2e"), "%252e");
    }

    #[test]
    fn path_refuses_segments_that_change_the_route() {
        for bad in ["", "  ", ".", ".."] {
            assert!(
                path("/api/v1/stocks/{}/quote", &[("ticker", bad)]).is_err(),
                "{bad:?}"
            );
        }
        assert_eq!(
            path("/api/v1/x/{}/y/{}", &[("a", "A/B"), ("b", "..x")]).unwrap(),
            "/api/v1/x/A%2FB/y/..x"
        );
    }

    #[test]
    fn whole_floats_drop_the_fraction() {
        let n = serde_json::Number::from_f64(10.0).unwrap();
        assert_eq!(number_text(&n), "10");
        let n = serde_json::Number::from_f64(2.5).unwrap();
        assert_eq!(number_text(&n), "2.5");
    }
}
