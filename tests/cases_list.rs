//! Integration tests for `JLC::cases_list` against a local mock server.

use jl::{Error, JLC};
use wiremock::matchers::{basic_auth, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const PATH: &str = "/j-lawyer-io/rest/v1/cases/list";
const USER: &str = "admin";
const PASSWORD: &str = "secret";

fn case_json(id: &str) -> serde_json::Value {
    serde_json::json!({
        "dateChanged": "2026-03-01T10:15:30+01:00[Europe/Berlin]",
        "externalId": null,
        "fileNumber": "00012/26",
        "id": id,
        "name": "Müller ./. Schmidt",
        "reason": "Kaufvertrag"
    })
}

/// Starts a mock server and returns it with its host and port.
async fn server() -> (MockServer, String, u16) {
    let server = MockServer::start().await;
    let addr = *server.address();
    (server, addr.ip().to_string(), addr.port())
}

#[tokio::test]
async fn returns_cases_and_sends_basic_auth() {
    let (server, host, port) = server().await;
    Mock::given(method("GET"))
        .and(path(PATH))
        .and(basic_auth(USER, PASSWORD))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!([case_json("a"), case_json("b")])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let jlc = JLC::new(USER, PASSWORD, &host, port, false);
    let cases = jlc.cases_list().await.expect("cases");

    assert_eq!(cases.len(), 2);
    assert!(cases[0].to_string().contains("ID:           a"));
    assert!(cases[1].to_string().contains("ID:           b"));
}

/// The server omits `null` fields and sends the external ID as `externalId`.
#[tokio::test]
async fn external_id_is_read_and_displayed() {
    let (server, host, port) = server().await;
    let mut with_ext = case_json("a");
    with_ext["externalId"] = serde_json::json!("EXT-TEST-1");
    let mut without_ext = case_json("b");
    without_ext.as_object_mut().unwrap().remove("externalId");
    Mock::given(method("GET"))
        .and(path(PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([with_ext, without_ext])),
        )
        .mount(&server)
        .await;

    let jlc = JLC::new(USER, PASSWORD, &host, port, false);
    let cases = jlc.cases_list().await.expect("cases");

    assert!(cases[0].to_string().contains("Externe ID:   EXT-TEST-1\n"));
    assert!(!cases[1].to_string().contains("Externe ID"));
}

#[tokio::test]
async fn empty_list() {
    let (server, host, port) = server().await;
    Mock::given(method("GET"))
        .and(path(PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .mount(&server)
        .await;

    let jlc = JLC::new(USER, PASSWORD, &host, port, false);
    assert!(jlc.cases_list().await.expect("cases").is_empty());
}

#[tokio::test]
async fn client_is_reusable() {
    let (server, host, port) = server().await;
    Mock::given(method("GET"))
        .and(path(PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .expect(2)
        .mount(&server)
        .await;

    let jlc = JLC::new(USER, PASSWORD, &host, port, false);
    jlc.cases_list().await.expect("first call");
    jlc.cases_list().await.expect("second call");
}

#[tokio::test]
async fn unauthorized_is_status_error() {
    let (server, host, port) = server().await;
    Mock::given(method("GET"))
        .and(path(PATH))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;

    let jlc = JLC::new(USER, "wrong", &host, port, false);
    match jlc.cases_list().await {
        Err(Error::Status(status)) => assert_eq!(status.as_u16(), 401),
        other => panic!("expected Error::Status(401), got {other:?}"),
    }
}

#[tokio::test]
async fn invalid_body_is_json_error() {
    let (server, host, port) = server().await;
    Mock::given(method("GET"))
        .and(path(PATH))
        .respond_with(ResponseTemplate::new(200).set_body_string("<html>not json</html>"))
        .mount(&server)
        .await;

    let jlc = JLC::new(USER, PASSWORD, &host, port, false);
    let err = jlc.cases_list().await.unwrap_err();
    assert!(matches!(err, Error::Json(_)));
    assert_eq!(err.to_string(), "Antwort des j-lawyer-Servers konnte nicht verarbeitet werden");
}

#[tokio::test]
async fn unreachable_server_is_http_error() {
    // Bind and immediately drop a listener so the port is (very likely) closed.
    // (A dropped wiremock MockServer goes back to a pool and keeps listening.)
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let host = "127.0.0.1".to_owned();

    let jlc = JLC::new(USER, PASSWORD, &host, port, false);
    let err = jlc.cases_list().await.unwrap_err();
    assert!(matches!(err, Error::Http(_)));
    assert_eq!(err.to_string(), "Anfrage an den j-lawyer-Server fehlgeschlagen");
    // The technical cause stays available for logging.
    assert!(std::error::Error::source(&err).is_some());
}
