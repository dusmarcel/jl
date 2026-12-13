//! Integration tests for `JLC::calendars_list` against a local mock server.

use jl::{Error, JLC};
use wiremock::matchers::{basic_auth, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const PATH: &str = "/j-lawyer-io/rest/v4/calendars/list";
const USER: &str = "admin";
const PASSWORD: &str = "secret";

fn calendar_json(id: &str) -> serde_json::Value {
    serde_json::json!({
        "background": -3355444,
        "cloudHost": null,
        "cloudPath": null,
        "cloudPort": 0,
        "cloudSsl": false,
        "displayName": "Fristen",
        "eventType": "RESPITE",
        "href": null,
        "id": id
    })
}

/// Starts a mock server and returns it with its host and port.
async fn server() -> (MockServer, String, u16) {
    let server = MockServer::start().await;
    let addr = *server.address();
    (server, addr.ip().to_string(), addr.port())
}

#[tokio::test]
async fn returns_calendars_and_sends_basic_auth() {
    let (server, host, port) = server().await;
    Mock::given(method("GET"))
        .and(path(PATH))
        .and(basic_auth(USER, PASSWORD))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!([calendar_json("a"), calendar_json("b")])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let jlc = JLC::new(USER, PASSWORD, &host, port, false);
    let calendars = jlc.calendars_list().await.expect("calendars");

    assert_eq!(calendars.len(), 2);
    assert!(calendars[0].to_string().ends_with("ID:                  a"));
    assert!(calendars[1].to_string().ends_with("ID:                  b"));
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
    assert!(jlc.calendars_list().await.expect("calendars").is_empty());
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
    match jlc.calendars_list().await {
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
    assert!(matches!(jlc.calendars_list().await, Err(Error::Json(_))));
}

/// One unparsable calendar makes the whole list fail.
#[tokio::test]
async fn single_invalid_calendar_fails_whole_list() {
    let (server, host, port) = server().await;
    let mut broken = calendar_json("b");
    broken["displayName"] = serde_json::Value::Null;
    Mock::given(method("GET"))
        .and(path(PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([calendar_json("a"), broken])),
        )
        .mount(&server)
        .await;

    let jlc = JLC::new(USER, PASSWORD, &host, port, false);
    assert!(matches!(jlc.calendars_list().await, Err(Error::Json(_))));
}

#[tokio::test]
async fn unreachable_server_is_http_error() {
    // Bind and immediately drop a listener so the port is (very likely) closed.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    let jlc = JLC::new(USER, PASSWORD, "127.0.0.1", port, false);
    assert!(matches!(jlc.calendars_list().await, Err(Error::Http(_))));
}
