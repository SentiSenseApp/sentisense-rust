//! The preview envelope.

use serde::{Deserialize, Serialize};

use crate::types::{DossierAllowance, UpgradeHint};

/// The envelope tier-gated endpoints answer with: the payload is in [`data`](Self::data).
///
/// On the free plan some endpoints return a shorter preview. `is_preview` says whether you
/// got one, `preview_reason` why, and `total_count` how large the full result is, so you can
/// render "showing N of total". The envelope is returned as sent: read rows from `data`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PreviewResponse<T> {
    /// `true` when the payload was shortened for your plan.
    pub is_preview: bool,
    /// `"PRO_REQUIRED"` on a preview, `None` on a full response.
    #[serde(default)]
    pub preview_reason: Option<String>,
    /// How to lift the gate. Present only on a preview; absent from full responses. Show
    /// `message` and `url` to your user rather than hard-coding a price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeHint>,
    /// `true` only when a free caller received real, full data because the ticker is one of
    /// the sample companies. It never marks placeholder data. Absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_company: Option<bool>,
    /// Size of the full result set, before any truncation your response went through.
    ///
    /// Sent whenever the server knows that number and the response might not hold all of it:
    /// on a preview, and on a paged endpoint such as `politicians().activity()`, where it is
    /// the full match count for your filters on every tier. Absent on endpoints that simply
    /// return everything, so `None` means "count `data`", never "zero results".
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub total_count: Option<i64>,
    /// Sent, when available, only on options summary responses
    /// (`stocks().options_summary()`) for a free key: how many full dossiers the account has
    /// left this calendar month, and when that count resets. Treat it as optional on every
    /// response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dossier_allowance: Option<DossierAllowance>,
    /// The payload.
    pub data: T,
    /// Envelope fields this version does not declare, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
