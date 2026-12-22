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
    /// Companies only: `"public_tracked"` (listed on a market we price), `"public_untracked"`
    /// (listed on a market we do not price) or `"private"`. Absent for every other entity.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_coverage: Option<String>,
    /// The untracked listing as one string, such as `"KRX: 005930"`. Present only with
    /// `"public_untracked"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing: Option<String>,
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

/// A reference to another entity in a profile or relationship.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityReference {
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Entity type.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Ticker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    /// Listing coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_coverage: Option<String>,
    /// Exchange and symbol for a public company outside price coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One variant of a product family.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityModelLine {
    /// Name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Introduced.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduced: Option<String>,
    /// Retired.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retired: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A leadership role at a company.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityRole {
    /// Role.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Start of the role, when known.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// End of the role, when known.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// Company.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<EntityReference>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A company this person founded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityFounding {
    /// Year.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<String>,
    /// Company.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<EntityReference>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Curated facts about an entity. The available facts depend on its type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityProfile {
    /// About.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// Other names for the entity.
    #[serde(default, deserialize_with = "crate::de::optional_list")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<String>>,
    /// Maker.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maker: Option<EntityReference>,
    /// Family.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<EntityReference>,
    /// Introduced.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduced: Option<String>,
    /// Retired.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retired: Option<String>,
    /// Model lines.
    #[serde(default, deserialize_with = "crate::de::optional_list")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_lines: Option<Vec<EntityModelLine>>,
    /// Apple App Store link.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_store_url: Option<String>,
    /// Account handle without the leading @.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_handle: Option<String>,
    /// Roles.
    #[serde(default, deserialize_with = "crate::de::optional_list")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<EntityRole>>,
    /// Founder of.
    #[serde(default, deserialize_with = "crate::de::optional_list")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub founder_of: Option<Vec<EntityFounding>>,
    /// Nationality.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nationality: Option<String>,
    /// Founded.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub founded: Option<String>,
    /// Headquarters.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headquarters: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Details of a relationship, such as a leadership tenure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityRelationProperties {
    /// Role.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Start of the role, when known.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// End of the role, when known.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// Year.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<String>,
    /// Introduced.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduced: Option<String>,
    /// Retired.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retired: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// How a related entity is connected to the requested entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityRelation {
    /// Relationship type.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Direction from the requested entity, inbound, outbound or mutual.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Properties.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<EntityRelationProperties>,
    /// Intermediate company on a two-step relationship.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<EntityReference>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// The requested entity or one of its related entities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityDetailRow {
    /// Entity id, such as `"kb-person-65"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Display name.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Entity type.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Public URL slug.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Related stock.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_stock: Option<String>,
    /// Title.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Category.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Listing coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_coverage: Option<String>,
    /// Exchange and symbol for a public company outside price coverage.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing: Option<String>,
    /// Apple App Store identifier.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    /// SEC company number, as ten-digit text. Companies only.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cik: Option<String>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An entity tied to the one you asked for, with the `relation` between them. Address it by
/// `urlSlug` and label it with `displayName`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RelatedEntity {
    /// Human-readable name, e.g. `"Elon Musk"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Entity type, e.g. `"PERSON"`, `"COMPANY"`, `"PRODUCT_OR_SERVICE"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Handle the metric, document and ontology calls address this entity by. `null` when it
    /// has none.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_slug: Option<String>,
    /// Ticker of the stock this entity is most closely related to, when it has one.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_stock: Option<String>,
    /// A person's title. `null` for non-people.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Category of a product, topic or organization.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Companies only: `"public_tracked"` (listed on a market we price), `"public_untracked"`
    /// (listed on a market we do not price) or `"private"`. Absent for every other entity.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_coverage: Option<String>,
    /// The untracked listing as one string, such as `"KRX: 005930"`. Present only with
    /// `"public_untracked"`.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing: Option<String>,
    /// App Store id when the product has a tracked companion app.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    /// How it is tied to the entity you asked for.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<EntityRelation>,
    /// Fields the API sent that this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An entity profile, recent metrics and typed relationships.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EntityDetail {
    /// Entity.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity: Option<EntityDetailRow>,
    /// Description.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Profile.
    #[serde(default, deserialize_with = "crate::de::field")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<EntityProfile>,
    /// Seven-day averages keyed by `sentiment`, `mentions` and `sentisense_score`.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub latest_metrics: std::collections::HashMap<String, f64>,
    /// Related entities.
    #[serde(default, deserialize_with = "crate::de::field")]
    pub related_entities: Vec<RelatedEntity>,
    /// Undeclared response fields, by wire name.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
