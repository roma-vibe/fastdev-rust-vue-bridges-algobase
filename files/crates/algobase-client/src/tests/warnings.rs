//! `warnings` of recommend and search answers: read when present, empty when omitted.

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

use super::client;
use crate::{RankOptions, RankWarning, RecommendRequest, SearchRequest};

#[tokio::test]
async fn recommend_reads_warnings_with_and_without_attr() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/recommend"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "id": "p1", "score": 0.5 }],
            "algorithm": "popularity@1", "dataHash": "abc",
            "warnings": [
                { "code": "unknown_attr", "attr": "colour" },
                { "code": "cold_start" }
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;
    let ranked = client(&server)
        .recommend(&RecommendRequest::for_user("u7"), &RankOptions::default())
        .await
        .unwrap();
    assert_eq!(
        ranked.warnings,
        vec![
            RankWarning {
                code: "unknown_attr".to_owned(),
                attr: Some("colour".to_owned()),
            },
            RankWarning {
                code: "cold_start".to_owned(),
                attr: None,
            },
        ]
    );
}

#[tokio::test]
async fn search_without_warnings_has_none() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [], "algorithm": "bm25@1", "dataHash": "abc"
        })))
        .expect(1)
        .mount(&server)
        .await;
    let ranked = client(&server)
        .search(&SearchRequest::new("shoes"), &RankOptions::default())
        .await
        .unwrap();
    assert!(ranked.warnings.is_empty());
}
