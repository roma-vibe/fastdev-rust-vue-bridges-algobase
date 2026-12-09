//! Every call: path, bearer key, exact body, answer.

use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, ResponseTemplate};

use super::{KEY, client};
use crate::types::{Filter, ModelStatus, Rules};
use crate::{Event, Item, RankOptions, RecommendRequest, SearchRequest};

fn bearer() -> String {
    format!("Bearer {KEY}")
}

#[tokio::test]
async fn upsert_items_sends_exact_body_with_bearer_key() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/items"))
        .and(header("authorization", bearer().as_str()))
        .and(body_json(json!({ "items": [
            { "id": "p1", "attrs": { "title": "Red shoes", "price": 59.0, "inStock": true,
              "tags": ["red", "sale"] }, "createdMs": 1_765_000_000_000_i64 },
            { "id": "p2" }
        ] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "upserted": 2 })))
        .expect(1)
        .mount(&server)
        .await;
    let items = vec![
        Item::new("p1")
            .attr("title", "Red shoes")
            .attr("price", 59.0)
            .attr("inStock", true)
            .attr("tags", vec!["red".to_owned(), "sale".to_owned()])
            .created_ms(1_765_000_000_000),
        Item::new("p2"),
    ];
    assert_eq!(client(&server).upsert_items(&items).await.unwrap(), 2);
}

#[tokio::test]
async fn upsert_items_splits_into_calls_of_1000_and_skips_empty() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/items"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "upserted": 1000 })))
        .expect(2)
        .mount(&server)
        .await;
    let items: Vec<Item> = (0..1500).map(|i| Item::new(format!("i{i}"))).collect();
    let client = client(&server);
    assert_eq!(client.upsert_items(&items).await.unwrap(), 2000);
    assert_eq!(client.upsert_items(&[]).await.unwrap(), 0);
}

#[tokio::test]
async fn remove_items_posts_ids() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/items/remove"))
        .and(header("authorization", bearer().as_str()))
        .and(body_json(json!({ "ids": ["p1", "p2"] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "removed": 1 })))
        .expect(1)
        .mount(&server)
        .await;
    let ids = vec!["p1".to_owned(), "p2".to_owned()];
    assert_eq!(client(&server).remove_items(&ids).await.unwrap(), 1);
}

#[tokio::test]
async fn send_events_sends_ts_ms_and_value_only_when_set() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/events"))
        .and(header("authorization", bearer().as_str()))
        .and(body_json(json!({ "events": [
            { "user": "u7", "item": "p1", "kind": "rating", "tsMs": 1000, "value": 4.0 },
            { "user": "u7", "item": "p9", "kind": "view", "tsMs": 2000 }
        ] })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "accepted": 1, "skipped": 1 })),
        )
        .expect(1)
        .mount(&server)
        .await;
    let events = vec![
        Event::new("u7", "p1", "rating", 1000).value(4.0),
        Event::new("u7", "p9", "view", 2000),
    ];
    let result = client(&server).send_events(&events).await.unwrap();
    assert_eq!((result.accepted, result.skipped), (1, 1));
}

#[tokio::test]
async fn recommend_sends_request_and_options_and_reads_extra_fields() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/recommend"))
        .and(header("authorization", bearer().as_str()))
        .and(query_param("model", "m-1"))
        .and(query_param("expand", "true"))
        .and(body_json(json!({
            "user": "u7", "contextItems": ["p2"], "k": 5,
            "rules": { "excludeSeen": true,
                       "filter": { "op": "range", "attr": "price", "lte": 100.0 } }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "id": "p1", "score": 0.9, "rank": 1 }],
            "algorithm": "item-item@1", "dataHash": "abc", "newField": true,
            "details": [{ "id": "p1", "attrs": { "title": "Red shoes" } }]
        })))
        .expect(1)
        .mount(&server)
        .await;
    let request = RecommendRequest {
        context_items: vec!["p2".to_owned()],
        k: 5,
        rules: Rules {
            exclude_seen: true,
            filter: Some(Filter::Range {
                attr: "price".to_owned(),
                gte: None,
                lte: Some(100.0),
            }),
            ..Rules::default()
        },
        ..RecommendRequest::for_user("u7")
    };
    let options = RankOptions {
        model: Some("m-1".to_owned()),
        expand: true,
    };
    let ranked = client(&server).recommend(&request, &options).await.unwrap();
    assert_eq!(ranked.items[0].id, "p1");
    assert_eq!(ranked.algorithm, "item-item@1");
    assert_eq!(ranked.details.unwrap()[0].id, "p1");
}

#[tokio::test]
async fn search_sends_query_without_empty_rules_or_options() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/search"))
        .and(header("authorization", bearer().as_str()))
        .and(query_param_is_missing("expand"))
        .and(query_param_is_missing("model"))
        .and(body_json(json!({ "query": "red shoes", "k": 10 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [], "algorithm": "bm25@1", "dataHash": "abc"
        })))
        .expect(1)
        .mount(&server)
        .await;
    let request = SearchRequest::new("red shoes");
    let ranked = client(&server)
        .search(&request, &RankOptions::default())
        .await
        .unwrap();
    assert!(ranked.items.is_empty());
    assert!(ranked.details.is_none());
}

#[tokio::test]
async fn fit_and_model_follow_training() {
    let server = wiremock::MockServer::start().await;
    let model = |status: &str| {
        json!({ "id": "m-1", "projectId": "p-1", "algorithm": "item-item", "algorithmVersion": 1,
                "task": "recommend", "params": {}, "status": status, "error": null,
                "active": false, "createdAt": 1 })
    };
    Mock::given(method("POST"))
        .and(path("/api/projects/p-1/models"))
        .and(header("authorization", bearer().as_str()))
        .and(body_json(
            json!({ "algorithm": "item-item", "params": { "neighbours": 100 } }),
        ))
        .respond_with(ResponseTemplate::new(202).set_body_json(model("training")))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/projects/p-1/models/m-1"))
        .and(header("authorization", bearer().as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(model("ready")))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    let params = json!({ "neighbours": 100 });
    let started = client.fit("item-item", Some(&params)).await.unwrap();
    assert_eq!(started.status, ModelStatus::Training);
    assert_eq!(
        client.model("m-1").await.unwrap().status,
        ModelStatus::Ready
    );
}
