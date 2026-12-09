//! `algobase-client`: the client of the algobase provider (recommendations and search as a
//! service), see `docs/algobase.md`.
//!
//! - [`config`]: [`AlgobaseConfig`] from `ALGOBASE_URL`, `ALGOBASE_API_KEY`, `ALGOBASE_PROJECT`
//! - [`client`]: [`AlgobaseClient`], one typed method per provider call
//! - [`types`]: the request and response shapes of the provider's contract (camelCase JSON)
//! - [`error`]: [`AlgobaseError`], including the provider's `{"error": {"code", "message"}}`
//!
//! In a service's `build(ctx)`, pass `|key| ctx.config.var(key)` as the lookup and
//! `ctx.http.clone()` as the client (the provider is a fixed host from `.env`, not a user URL):
//!
//! ```no_run
//! # fn demo(
//! #     http: reqwest::Client,
//! #     lookup: impl Fn(&str) -> Option<String>,
//! # ) -> Result<(), algobase_client::AlgobaseError> {
//! use algobase_client::{AlgobaseClient, AlgobaseConfig};
//! let config = AlgobaseConfig::from_lookup(lookup)?;
//! let algobase = AlgobaseClient::new(config, http);
//! # drop(algobase);
//! # Ok(())
//! # }
//! ```

pub mod client;
pub mod config;
pub mod error;
pub mod types;

pub use client::{AlgobaseClient, RankOptions};
pub use config::AlgobaseConfig;
pub use error::AlgobaseError;
pub use types::{
    AttrValue, Boost, Diversity, Event, EventsResult, Filter, Item, Model, ModelStatus,
    RankWarning, Ranked, RecommendRequest, Rules, Scored, SearchRequest,
};

#[cfg(test)]
mod tests;
