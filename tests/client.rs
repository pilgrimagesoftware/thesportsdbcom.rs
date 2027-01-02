//! Network behavior against a local mock server.
#![cfg(feature = "http-client")]

use thesportsdbcom::{
    models::{LiveScore, Sport, Team},
    Client, Error,
};
use wiremock::{
    matchers::{header, method, path, query_param},
    Mock, MockServer, ResponseTemplate,
};

async fn serve(status: u16, body: &str) -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(status).set_body_string(body))
        .mount(&server)
        .await;
    let client = Client::with_base_url("123", &server.uri()).expect("client");

    (server, client)
}

async fn failure(status: u16, body: &str) -> Error {
    let (_server, client) = serve(status, body).await;

    Sport::list(&client).await.expect_err("request should fail")
}

#[tokio::test]
async fn sends_key_in_path_and_encodes_query() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/json/123/searchteams.php"))
        .and(query_param("t", "A&B United"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/searchteams.json")),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::with_base_url("123", &server.uri()).expect("client");

    let teams = Team::search(&client, "A&B United").await.expect("teams");

    assert_eq!(teams[0].id_team, 133_604);
}

#[tokio::test]
async fn livescore_uses_v2_and_sends_key_as_header() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/json/livescore/soccer"))
        .and(header("X-API-KEY", "premium1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/livescore.json")),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::with_base_url("premium1", &server.uri()).expect("client");

    let scores = LiveScore::list(&client, "soccer").await.expect("scores");

    assert_eq!(scores[0].home_score, Some(1));
}

#[tokio::test]
async fn null_results_are_empty() {
    let (_server, client) = serve(200, r#"{"teams":null}"#).await;

    assert!(Team::search(&client, "x").await.expect("empty").is_empty());
    assert!(Team::get(&client, 1).await.expect("none").is_none());
}

#[tokio::test]
async fn maps_error_responses() {
    assert!(matches!(
        failure(429, "error code: 1015").await,
        Error::RateLimited
    ));
    assert!(matches!(
        failure(400, r#"{"Message":"Invalid Premium API key"}"#).await,
        Error::InvalidApiKey
    ));
    assert!(matches!(failure(401, "").await, Error::InvalidApiKey));
    assert!(matches!(
        failure(500, "boom").await,
        Error::Api { status: 500, .. }
    ));
    assert!(matches!(
        failure(200, r#"{"Message":"nope"}"#).await,
        Error::Api { status: 200, .. }
    ));
    assert!(matches!(failure(200, "<html>").await, Error::Decode(_)));
    assert!(matches!(
        failure(200, r#"{"sports":[{"idSport":"x"}]}"#).await,
        Error::Decode(_)
    ));
}

#[tokio::test]
async fn transport_errors_do_not_leak_the_key() {
    let client = Client::with_base_url("secretkey", "http://127.0.0.1:1").expect("client");

    let error = Sport::list(&client).await.expect_err("nothing listens");

    assert!(matches!(error, Error::Transport(_)));
    assert!(!format!("{error:?} {client:?}").contains("secretkey"));
}

#[test]
fn rejects_unusable_keys() {
    for key in ["", "a/b", "..", "a?b"] {
        assert!(
            matches!(Client::new(key), Err(Error::InvalidApiKey)),
            "{key}"
        );
    }
}
