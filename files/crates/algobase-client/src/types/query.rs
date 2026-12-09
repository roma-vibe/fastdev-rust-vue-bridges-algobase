//! Serve side: recommendation and search requests, their answers, and trained models.

use serde::{Deserialize, Serialize};

use super::{Item, Rules};

/// Default number of results.
pub const DEFAULT_K: u32 = 10;

/// "What should this user see next?" or, with `contextItems` and no user, "what goes with
/// these items?". Sent as `{"user"?, "contextItems"?, "k", "rules"?}`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommendRequest {
    /// The user to recommend for. `None`: anonymous (popular, or similar to `context_items`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// Items of the current session or page, newest first: they act as fresh history.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub context_items: Vec<String>,
    /// How many results (1..=200, default 10).
    pub k: u32,
    #[serde(skip_serializing_if = "Rules::is_empty")]
    pub rules: Rules,
}

impl Default for RecommendRequest {
    fn default() -> Self {
        Self {
            user: None,
            context_items: Vec::new(),
            k: DEFAULT_K,
            rules: Rules::default(),
        }
    }
}

impl RecommendRequest {
    /// Recommendations for a user.
    #[must_use]
    pub fn for_user(user: impl Into<String>) -> Self {
        Self {
            user: Some(user.into()),
            ..Self::default()
        }
    }

    /// "Goes with these items" (a product page, a cart), for anyone.
    #[must_use]
    pub fn for_items(items: Vec<String>) -> Self {
        Self {
            context_items: items,
            ..Self::default()
        }
    }
}

/// Full-text search over the catalog's search fields. Sent as `{"query", "k", "rules"?}`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    pub query: String,
    /// How many results (1..=200, default 10).
    pub k: u32,
    #[serde(skip_serializing_if = "Rules::is_empty")]
    pub rules: Rules,
}

impl SearchRequest {
    /// A search for `query` with the default `k` and no rules.
    #[must_use]
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            k: DEFAULT_K,
            rules: Rules::default(),
        }
    }
}

/// One result.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scored {
    pub id: String,
    /// Higher is better; comparable only within one answer.
    pub score: f32,
}

/// The answer to a recommend or search request.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ranked {
    pub items: Vec<Scored>,
    /// Algorithm id and version that produced it, e.g. `item-item@1`.
    pub algorithm: String,
    /// Hash of the data the model was trained on.
    pub data_hash: String,
    /// The items of the results, in the same order (only with `expand`).
    #[serde(default)]
    pub details: Option<Vec<Item>>,
    /// Notes about a request the provider answered anyway (omitted when there are none).
    #[serde(default)]
    pub warnings: Vec<RankWarning>,
}

/// A note in an answer, e.g. a rule on an attribute the catalog schema does not declare. Log it
/// for the developers; it never changes how the results are used.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RankWarning {
    /// Stable machine-readable code.
    pub code: String,
    /// The attribute it is about, when there is one.
    #[serde(default)]
    pub attr: Option<String>,
}

/// State of a trained model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelStatus {
    Training,
    Ready,
    Failed,
    /// The catalog schema, weights or events changed in a way that needs a refit.
    Stale,
    /// A status this client does not know yet.
    #[serde(other)]
    Unknown,
}

/// A trained (or training) model of the provider project.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: String,
    pub algorithm: String,
    /// `recommend` or `search`.
    pub task: String,
    pub status: ModelStatus,
    /// Why training failed.
    #[serde(default)]
    pub error: Option<String>,
    /// Requests use the active model of their task.
    #[serde(default)]
    pub active: bool,
    /// Unix ms.
    pub created_at: i64,
}
