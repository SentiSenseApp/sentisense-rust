//! The ontology: tracked entities (people, companies, products, organizations) and entity search.

#[allow(unused_imports)]
use super::*;
use serde::{Deserialize, Serialize};

/// An ontology entity, as returned by `ontology().popular_entities()`. Address it by
/// `urlSlug` and label it with `displayName`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Entity {
    /// Entity id as sent by the API.
    /// **Deprecated:** Not a stable public identifier and may stop being sent. Use `urlSlug`
    /// to refer to an entity.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Human-readable name, e.g. `"Elon Musk"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Entity type, e.g. `"PERSON"`, `"COMPANY"`, `"PRODUCT_OR_SERVICE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Ticker of the stock this entity is most closely related to, when it has one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_stock: Option<String>,
    /// Handle the metric and document endpoints address this entity by. `null` when it has none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// A person's title. `null` for non-people.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// A product's category. `null` for non-products.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Icon image URL, or `null` when none is assigned.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// App Store id when the product has a tracked companion app. Omitted otherwise.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One ranked match from `client.ontology().search_entities()`.
///
/// `urlSlug` is the handle the metric endpoints address an entity by, which is the reason
/// this endpoint exists: it answers "what is the handle for the thing I typed".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntitySearchResult {
    /// The API's `name` value.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Stable handle for this entity, or `null` when it has none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// `"person"`, `"company"`, `"product"`, `"organization"`, `"etf"`, `"topic"`, `"country"`.
    ///
    /// Known values include `"person"`, `"company"`, `"product"`, `"organization"`, `"etf"`, `"topic"`, `"country"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The listed symbol for a tradeable entity, `null` for everything else.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Options for `client.ontology().search_entities()`.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SearchEntitiesOptions {
    /// Narrow to one entity type. An unrecognised value is rejected with a 400.
    ///
    /// Known values include `"person"`, `"company"`, `"product"`, `"organization"`, `"etf"`, `"topic"`, `"country"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Matches to return, 1 to 25. Omitted, the API applies its own default of 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl SearchEntitiesOptions {
    /// An empty value: every field unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `type`.
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Sets `limit`.
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.limit = Some(value.into());
        self
    }
}
