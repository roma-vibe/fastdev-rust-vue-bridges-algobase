//! Settings from `.env` and URL building.

use std::collections::HashMap;

use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::KEY;
use crate::config::DEFAULT_URL;
use crate::{AlgobaseClient, AlgobaseConfig, AlgobaseError};

fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |key| map.get(key).cloned()
}

#[test]
fn reads_keys_with_default_url() {
    let config = AlgobaseConfig::from_lookup(lookup(&[
        ("ALGOBASE_API_KEY", KEY),
        ("ALGOBASE_PROJECT", "p"),
    ]))
    .unwrap();
    assert_eq!(config.url.as_str(), format!("{DEFAULT_URL}/"));
    assert_eq!(config.project, "p");
    assert_eq!(config.api_key, KEY);
}

#[test]
fn missing_or_blank_keys_are_config_errors() {
    let no_key = AlgobaseConfig::from_lookup(lookup(&[("ALGOBASE_PROJECT", "p")]));
    assert!(matches!(no_key, Err(AlgobaseError::Config(m)) if m.contains("ALGOBASE_API_KEY")));
    let blank = AlgobaseConfig::from_lookup(lookup(&[
        ("ALGOBASE_API_KEY", KEY),
        ("ALGOBASE_PROJECT", " "),
    ]));
    assert!(matches!(blank, Err(AlgobaseError::Config(m)) if m.contains("ALGOBASE_PROJECT")));
    let bad_url = AlgobaseConfig::new("ftp://example.com", KEY, "p");
    assert!(matches!(bad_url, Err(AlgobaseError::Config(_))));
}

#[test]
fn debug_never_shows_the_key() {
    let config = AlgobaseConfig::new(DEFAULT_URL, KEY, "p").unwrap();
    let client = AlgobaseClient::new(config, reqwest::Client::new());
    let shown = format!("{client:?}");
    assert!(!shown.contains(KEY));
    assert!(shown.contains("<redacted>"));
}

#[tokio::test]
async fn base_path_is_kept_and_project_id_is_encoded() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/algobase/api/projects/a%20b%2Fc/models/m-1"))
        .and(header("authorization", format!("Bearer {KEY}").as_str()))
        .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({
            "error": { "code": "not_found", "message": "Not found" }
        })))
        .expect(1)
        .mount(&server)
        .await;
    let url = format!("{}/algobase/", server.uri());
    let config = AlgobaseConfig::new(&url, KEY, "a b/c").unwrap();
    let err = AlgobaseClient::new(config, reqwest::Client::new())
        .model("m-1")
        .await
        .unwrap_err();
    assert_eq!(err.status(), Some(404));
}
