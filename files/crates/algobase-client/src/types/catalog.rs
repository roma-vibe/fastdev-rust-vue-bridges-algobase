//! What the project sends: items of its catalog and events (who did what to which item).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Value of an item attribute. Its kind (keyword, keyword list, number, bool, text) is
/// declared once in the provider project's catalog schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AttrValue {
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<String>),
}

impl From<bool> for AttrValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f64> for AttrValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

/// Integers become JSON numbers (f64 at the provider, exact up to 2^53).
impl From<i64> for AttrValue {
    fn from(value: i64) -> Self {
        Self::Number(value as f64)
    }
}

impl From<&str> for AttrValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for AttrValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Vec<String>> for AttrValue {
    fn from(value: Vec<String>) -> Self {
        Self::List(value)
    }
}

/// Something that can be recommended or found: a product, a post, a video, a document.
/// Sent as `{"id", "attrs"?, "createdMs"?}`; the provider rejects other fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// The project's own primary key (at most 256 bytes). Never a title or a slug.
    pub id: String,
    /// Attribute values by name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attrs: BTreeMap<String, AttrValue>,
    /// When the item appeared, Unix ms (freshness).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_ms: Option<i64>,
}

impl Item {
    /// An item without attributes.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            attrs: BTreeMap::new(),
            created_ms: None,
        }
    }

    /// Adds an attribute: `Item::new("p1").attr("title", "Red shoes").attr("price", 59.0)`.
    #[must_use]
    pub fn attr(mut self, name: impl Into<String>, value: impl Into<AttrValue>) -> Self {
        self.attrs.insert(name.into(), value.into());
        self
    }

    /// Sets when the item appeared (Unix ms).
    #[must_use]
    pub fn created_ms(mut self, created_ms: i64) -> Self {
        self.created_ms = Some(created_ms);
        self
    }
}

/// One interaction: `user` did `kind` to `item` at `tsMs`. Sent as
/// `{"user", "item", "kind", "tsMs", "value"?}`; the provider rejects other fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// The project's user id (or a stable anonymous id).
    pub user: String,
    /// The item's id, as sent in [`Item::id`]. Events on unknown items are skipped.
    pub item: String,
    /// The event type: `view`, `click`, `cart`, `purchase`, `rating`… The provider project's
    /// weights decide what each kind is worth.
    pub kind: String,
    /// Unix ms.
    pub ts_ms: i64,
    /// Optional strength (a rating, a watch share); multiplies the kind's weight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f32>,
}

impl Event {
    /// An event without a value.
    #[must_use]
    pub fn new(
        user: impl Into<String>,
        item: impl Into<String>,
        kind: impl Into<String>,
        ts_ms: i64,
    ) -> Self {
        Self {
            user: user.into(),
            item: item.into(),
            kind: kind.into(),
            ts_ms,
            value: None,
        }
    }

    /// Sets the strength (e.g. the rating).
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }
}

/// Answer of [`crate::AlgobaseClient::send_events`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventsResult {
    /// Stored events.
    pub accepted: u64,
    /// Events on items the provider does not know (send the items first).
    pub skipped: u64,
}
