//! Business rules as data, applied by the provider to every algorithm's results: filter,
//! exclusions, boosts, diversity.

use serde::{Deserialize, Serialize};

use super::AttrValue;

/// A condition on item attributes, e.g. `{"op": "eq", "attr": "category", "value": "shoes"}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Filter {
    /// Every condition holds.
    And { all: Vec<Filter> },
    /// At least one condition holds.
    Or { any: Vec<Filter> },
    /// The condition does not hold.
    Not { filter: Box<Filter> },
    /// The attribute equals the value (for a keyword list: contains it).
    Eq { attr: String, value: AttrValue },
    /// The attribute equals one of the values (for a keyword list: shares one).
    In {
        attr: String,
        values: Vec<AttrValue>,
    },
    /// A number attribute within bounds (both inclusive, either may be absent).
    Range {
        attr: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gte: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lte: Option<f64>,
    },
    /// The item has the attribute.
    Exists { attr: String },
    /// The item id is one of these.
    Ids { ids: Vec<String> },
}

/// Multiplies the score of items matching `filter` by `factor` (> 1 promotes, < 1 demotes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boost {
    pub filter: Filter,
    pub factor: f32,
}

/// At most `maxPerValue` results share one value of `attr` (e.g. 2 per brand).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diversity {
    pub attr: String,
    pub max_per_value: u32,
}

/// Rules of one request.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    /// Only items matching this filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<Filter>,
    /// Drop items the user already interacted with (recommendations only).
    #[serde(default, skip_serializing_if = "is_false")]
    pub exclude_seen: bool,
    /// Never return these ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boosts: Vec<Boost>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diversity: Option<Diversity>,
}

impl Rules {
    /// True when the rules change nothing (then they are not sent).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// For `skip_serializing_if`, which passes a reference.
fn is_false(value: &bool) -> bool {
    !*value
}
