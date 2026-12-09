//! Error answers of the provider.

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::client;
use crate::{AlgobaseError, RankOptions, RecommendRequest};

#[tokio::test]
async fn error_body_becomes_api_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/recommend"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "error": { "code": "conflict", "message": "model is stale, refit" }
        })))
        .mount(&server)
        .await;
    let err = client(&server)
        .recommend(&RecommendRequest::for_user("u7"), &RankOptions::default())
        .await
        .unwrap_err();
    assert!(err.needs_model());
    assert_eq!(err.status(), Some(409));
    match err {
        AlgobaseError::Api { code, message, .. } => {
            assert_eq!(code, "conflict");
            assert_eq!(message, "model is stale, refit");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[tokio::test]
async fn non_json_error_body_keeps_status_and_text() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/items/remove"))
        .respond_with(ResponseTemplate::new(502).set_body_string("Bad gateway"))
        .mount(&server)
        .await;
    let err = client(&server)
        .remove_items(&["p1".to_owned()])
        .await
        .unwrap_err();
    match err {
        AlgobaseError::Api {
            status,
            code,
            message,
        } => {
            assert_eq!(status, 502);
            assert_eq!(code, "http_502");
            assert_eq!(message, "Bad gateway");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[tokio::test]
async fn unreadable_success_body_is_a_decode_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/events"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true })))
        .mount(&server)
        .await;
    let events = vec![crate::Event::new("u", "i", "view", 1)];
    let err = client(&server).send_events(&events).await.unwrap_err();
    assert!(matches!(err, AlgobaseError::Decode(_)));
}
