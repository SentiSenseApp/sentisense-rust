//! Accessors live on the envelope because only it knows why a value is absent.

use crate::types::*;
use serde_json::Value;

/// Why a headline value is unavailable.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FieldError {
    /// No value and no plan restriction was reported.
    #[error("missing field {field}")]
    #[non_exhaustive]
    Missing {
        /// Full wire path.
        field: &'static str,
    },
    /// The API explicitly listed this path in `withheldFields`.
    #[error("{field} withheld (required plan: {plan})")]
    #[non_exhaustive]
    Withheld {
        /// Full wire path.
        field: &'static str,
        /// Plan named by the API, or `unspecified` if omitted.
        plan: String,
    },
}

impl FieldError {
    /// The full wire path of the field, such as `"data.strongBuy"`.
    pub fn field(&self) -> &str {
        match self {
            FieldError::Missing { field } | FieldError::Withheld { field, .. } => field,
        }
    }

    /// The plan that includes the field, when the API withheld it. `None` when the value is
    /// simply missing.
    pub fn plan(&self) -> Option<&str> {
        match self {
            FieldError::Missing { .. } => None,
            FieldError::Withheld { plan, .. } => Some(plan),
        }
    }
}

fn listed(paths: &[String], name: &str) -> bool {
    paths.iter().any(|path| {
        if name.contains(['.', '[']) {
            return path == name;
        }
        let leaf = path.rsplit('.').next().unwrap_or(path);
        leaf == name || (name.contains('_') && leaf.eq_ignore_ascii_case(&name.replace('_', "")))
    })
}

fn require<T>(
    value: Option<T>,
    field: &'static str,
    paths: &[String],
    plan: Option<&str>,
) -> Result<T, FieldError> {
    if paths.iter().any(|path| path == field) {
        return Err(FieldError::Withheld {
            field,
            plan: plan.unwrap_or("unspecified").to_owned(),
        });
    }
    value.ok_or(FieldError::Missing { field })
}

fn plan(extra: &serde_json::Map<String, Value>) -> Option<&str> {
    extra
        .get("upgrade")
        .and_then(|u| u.get("plan"))
        .or_else(|| extra.get("plan"))
        .and_then(Value::as_str)
}

macro_rules! lookup {
    () => {
        /// Check a full wire path, a bare wire field name or its snake_case spelling.
        pub fn is_withheld(&self, name: &str) -> bool {
            listed(&self.withheld_fields, name)
        }
    };
}

impl<T> PreviewResponse<T> {
    lookup!();

    fn headline<V>(&self, value: Option<V>, field: &'static str) -> Result<V, FieldError> {
        let required = self
            .upgrade
            .as_ref()
            .and_then(|u| u.plan.as_deref())
            .or_else(|| self.preview_reason.as_deref()?.strip_suffix("_REQUIRED"))
            .or_else(|| plan(&self.extra));
        require(value, field, &self.withheld_fields, required)
    }
}

impl HoldersResponse {
    lookup!();
}
impl EarningsSummariesResponse {
    lookup!();
}
impl PoliticianDirectoryResponse {
    lookup!();
}
impl InstitutionListResponse {
    lookup!();
}
impl TrackerSnapshotResponse {
    lookup!();
}
impl PulseTrending {
    lookup!();
}
impl PulseStockProducts {
    lookup!();
}
impl PulseCompanySocial {
    lookup!();
}
impl PulseEntities {
    lookup!();
}

macro_rules! current {
    ($ty:ty) => {
        impl $ty {
            lookup!();
            /// Current price, including a zero unless the field is withheld.
            pub fn current(&self) -> Result<f64, FieldError> {
                require(
                    self.current_price,
                    "currentPrice",
                    &self.withheld_fields,
                    plan(&self.extra),
                )
            }
        }
    };
}
current!(StockPrice);
current!(StockQuote);
current!(EtfQuote);

macro_rules! headline {
    ($name:ident, $ty:ty, $wire:literal) => {
        #[doc = concat!("Read `data.", $wire, "` or explain its absence.")]
        pub fn $name(&self) -> Result<$ty, FieldError> {
            self.headline(
                self.data.as_ref().and_then(|d| d.$name),
                concat!("data.", $wire),
            )
        }
    };
}

impl PreviewResponse<Option<AnalystConsensus>> {
    headline!(strong_buy, i64, "strongBuy");
    headline!(buy, i64, "buy");
    headline!(hold, i64, "hold");
    headline!(sell, i64, "sell");
    headline!(strong_sell, i64, "strongSell");
    headline!(target_median, f64, "targetMedian");
    headline!(recommendation_mean, f64, "recommendationMean");
}

impl PreviewResponse<Option<StockSentiment>> {
    headline!(sentisense_score, f64, "sentisenseScore");
}

impl FundamentalsPe {
    lookup!();

    /// First forward fiscal year.
    pub fn fy1(&self) -> Result<&FundamentalsPeFiscalYear, FieldError> {
        require(
            self.forward.as_ref().and_then(|f| f.fy1.as_ref()),
            "forward.fy1",
            &self.withheld_fields,
            plan(&self.extra),
        )
    }

    /// Second forward fiscal year.
    pub fn fy2(&self) -> Result<&FundamentalsPeFiscalYear, FieldError> {
        require(
            self.forward.as_ref().and_then(|f| f.fy2.as_ref()),
            "forward.fy2",
            &self.withheld_fields,
            plan(&self.extra),
        )
    }
}
