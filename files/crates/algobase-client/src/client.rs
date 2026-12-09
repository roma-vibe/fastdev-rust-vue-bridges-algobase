//! [`AlgobaseClient`]: one method per provider call of a product (provider mode over HTTP).

use reqwest::{Method, RequestBuilder, Url};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::types::{Event, EventsResult, Item, Model, Ranked, RecommendRequest, SearchRequest};
use crate::{AlgobaseConfig, AlgobaseError};

/// Items (and ids to remove) per upload call: the provider's limit.
pub const MAX_ITEMS_PER_CALL: usize = 1000;
/// Events per upload call: the provider's limit.
pub const MAX_EVENTS_PER_CALL: usize = 5000;

/// Options of a recommend or search call.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RankOptions {
    /// A model of the project instead of the active one of the task.
    pub model: Option<String>,
    /// Also return the result items (`Ranked::details`).
    pub expand: bool,
}

/// Client of one provider project. Cheap to clone (the `reqwest::Client` is shared).
#[derive(Debug, Clone)]
pub struct AlgobaseClient {
    config: AlgobaseConfig,
    http: reqwest::Client,
}

#[derive(Serialize)]
struct ItemsBody<'a> {
    items: &'a [Item],
}

#[derive(Serialize)]
struct RemoveBody<'a> {
    ids: &'a [String],
}

#[derive(Serialize)]
struct EventsBody<'a> {
    events: &'a [Event],
}

#[derive(Serialize)]
struct FitBody<'a> {
    algorithm: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<&'a serde_json::Value>,
}

#[derive(Deserialize)]
struct Upserted {
    upserted: u64,
}

#[derive(Deserialize)]
struct Removed {
    removed: u64,
}

impl AlgobaseClient {
    /// A client over a shared HTTP client (in a service: `ctx.http.clone()`).
    #[must_use]
    pub fn new(config: AlgobaseConfig, http: reqwest::Client) -> Self {
        Self { config, http }
    }

    /// The settings in use.
    #[must_use]
    pub fn config(&self) -> &AlgobaseConfig {
        &self.config
    }

    /// Adds or replaces catalog items (same id = replace), in calls of at most
    /// [`MAX_ITEMS_PER_CALL`]. Returns how many were stored; an empty slice sends nothing.
    ///
    /// # Errors
    /// [`AlgobaseError::Api`] 400 naming the bad item (wrong attribute kind, unknown field);
    /// earlier chunks stay stored. Transport and decode errors as for every call.
    pub async fn upsert_items(&self, items: &[Item]) -> Result<u64, AlgobaseError> {
        let mut total = 0;
        for chunk in items.chunks(MAX_ITEMS_PER_CALL) {
            let request = self
                .request(Method::POST, &["items"])
                .json(&ItemsBody { items: chunk });
            total += Self::send::<Upserted>(request).await?.upserted;
        }
        Ok(total)
    }

    /// Removes items by id (they stop appearing in results), in calls of at most
    /// [`MAX_ITEMS_PER_CALL`] ids. Returns how many were removed.
    ///
    /// # Errors
    /// As for every call.
    pub async fn remove_items(&self, ids: &[String]) -> Result<u64, AlgobaseError> {
        let mut total = 0;
        for chunk in ids.chunks(MAX_ITEMS_PER_CALL) {
            let request = self
                .request(Method::POST, &["items", "remove"])
                .json(&RemoveBody { ids: chunk });
            total += Self::send::<Removed>(request).await?.removed;
        }
        Ok(total)
    }

    /// Appends events, in calls of at most [`MAX_EVENTS_PER_CALL`]. Events on items the
    /// provider does not know are counted in `skipped`: upload items first.
    ///
    /// # Errors
    /// [`AlgobaseError::Api`] 400 naming the bad event; earlier chunks stay stored.
    pub async fn send_events(&self, events: &[Event]) -> Result<EventsResult, AlgobaseError> {
        let mut total = EventsResult::default();
        for chunk in events.chunks(MAX_EVENTS_PER_CALL) {
            let request = self
                .request(Method::POST, &["events"])
                .json(&EventsBody { events: chunk });
            let result: EventsResult = Self::send(request).await?;
            total.accepted += result.accepted;
            total.skipped += result.skipped;
        }
        Ok(total)
    }

    /// Recommendations from the project's active `recommend` model (or `options.model`).
    ///
    /// # Errors
    /// [`AlgobaseError::Api`] 409 when there is no ready model or it is stale
    /// ([`AlgobaseError::needs_model`]): fit one; 400 for an invalid request.
    pub async fn recommend(
        &self,
        request: &RecommendRequest,
        options: &RankOptions,
    ) -> Result<Ranked, AlgobaseError> {
        let builder = self.rank_request("recommend", options).json(request);
        Self::send(builder).await
    }

    /// Search results from the project's active `search` model (or `options.model`).
    ///
    /// # Errors
    /// As for [`AlgobaseClient::recommend`].
    pub async fn search(
        &self,
        request: &SearchRequest,
        options: &RankOptions,
    ) -> Result<Ranked, AlgobaseError> {
        let builder = self.rank_request("search", options).json(request);
        Self::send(builder).await
    }

    /// Starts training `algorithm` (e.g. `item-item`, `bm25`) on the current data; the answer
    /// has status `training`. Poll [`AlgobaseClient::model`] until it is `ready`: a project's
    /// first ready model of a task becomes active by itself.
    ///
    /// # Errors
    /// [`AlgobaseError::Api`] 404 for an unknown algorithm, 400 for bad params.
    pub async fn fit(
        &self,
        algorithm: &str,
        params: Option<&serde_json::Value>,
    ) -> Result<Model, AlgobaseError> {
        let request = self
            .request(Method::POST, &["models"])
            .json(&FitBody { algorithm, params });
        Self::send(request).await
    }

    /// One model of the project (its training status).
    ///
    /// # Errors
    /// [`AlgobaseError::Api`] 404 for an unknown model.
    pub async fn model(&self, id: &str) -> Result<Model, AlgobaseError> {
        Self::send(self.request(Method::GET, &["models", id])).await
    }

    /// `{base}/api/projects/{project}/{tail…}` with the key and the timeout; every segment is
    /// percent-encoded.
    fn request(&self, method: Method, tail: &[&str]) -> RequestBuilder {
        self.request_to(method, self.url(tail))
    }

    fn request_to(&self, method: Method, url: Url) -> RequestBuilder {
        self.http
            .request(method, url)
            .bearer_auth(&self.config.api_key)
            .timeout(self.config.timeout)
    }

    fn rank_request(&self, task: &str, options: &RankOptions) -> RequestBuilder {
        let mut url = self.url(&[task]);
        {
            let mut query = url.query_pairs_mut();
            if let Some(model) = &options.model {
                query.append_pair("model", model);
            }
            if options.expand {
                query.append_pair("expand", "true");
            }
        }
        if url.query() == Some("") {
            url.set_query(None);
        }
        self.request_to(Method::POST, url)
    }

    fn url(&self, tail: &[&str]) -> Url {
        let mut url = self.config.url.clone();
        if let Ok(mut segments) = url.path_segments_mut() {
            segments
                .pop_if_empty()
                .extend(["api", "projects", self.config.project.as_str()])
                .extend(tail);
        }
        url
    }

    async fn send<T: DeserializeOwned>(request: RequestBuilder) -> Result<T, AlgobaseError> {
        let response = request.send().await?;
        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            return Err(AlgobaseError::from_response(status.as_u16(), &body));
        }
        serde_json::from_str(&body).map_err(|err| AlgobaseError::Decode(err.to_string()))
    }
}
