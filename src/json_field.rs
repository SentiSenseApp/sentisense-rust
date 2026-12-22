//! Reading a field by its wire name.

use serde::Serialize;
use serde_json::Value;

/// Read any field of a response by the name the API sends, typed or not.
///
/// A model keeps the fields this version does not declare in its `extra` map. A later 1.x release
/// can type one of them, which moves it out of `extra` and into a field of its own. Code that reads
/// it with [`json_field`](JsonField::json_field) keeps working on both sides of that change:
///
/// ```
/// use sentisense::{types::StoryCluster, JsonField};
///
/// let cluster: StoryCluster =
///     serde_json::from_str(r#"{"id": "a-story", "clusterSize": 4, "newField": true}"#).unwrap();
/// assert_eq!(cluster.json_field("clusterSize").unwrap(), 4); // typed
/// assert_eq!(cluster.json_field("newField").unwrap(), true); // not typed yet
/// assert_eq!(cluster.json_field("other"), None);
/// ```
///
/// Every model implements it.
pub trait JsonField: Serialize {
    /// The field with this wire name, such as `"changePercent"`. `None` when the answer had no
    /// value for it. A typed list or map that was absent reads as empty, as its field does.
    fn json_field(&self, name: &str) -> Option<Value> {
        match serde_json::to_value(self) {
            Ok(Value::Object(mut map)) => map.remove(name),
            _ => None,
        }
    }
}

impl<T: Serialize> JsonField for T {}
