//! The provider's contract, as this client sends and reads it. Requests serialise exactly the
//! fields the provider accepts (it rejects unknown ones); answers ignore fields they do not know.

mod catalog;
mod query;
mod rules;

pub use catalog::{AttrValue, Event, EventsResult, Item};
pub use query::{
    DEFAULT_K, Model, ModelStatus, RankWarning, Ranked, RecommendRequest, Scored, SearchRequest,
};
pub use rules::{Boost, Diversity, Filter, Rules};
