//! Inspect unsent HTTP requests and decode in-memory Linear responses.
mod transport;

use super::{prepare, read_response, Reply, Request};
use reqwest::StatusCode;
use serde_json::{json, Value};
use std::io;

fn unsent(request: &Request) -> reqwest::blocking::Request {
    prepare("lin_api_fixture", request)
        .unwrap()
        .build()
        .unwrap()
}

fn payload(request: &Request) -> Value {
    let built = unsent(request);
    serde_json::from_slice(built.body().unwrap().as_bytes().unwrap()).unwrap()
}

fn mock(request: &Request, body: &Value) -> Result<Reply, String> {
    read_response(request, StatusCode::OK, body.to_string().as_bytes())
}

fn node() -> Value {
    json!({
        "id": "uuid", "identifier": "APP-1", "title": "Fix #1",
        "description": null, "state": {"name": "Todo"}, "assignee": null
    })
}

fn page(has_more: bool, cursor: Option<&str>) -> Value {
    json!({"data":{"issues":{
        "nodes": [node()], "pageInfo":{"hasNextPage":has_more, "endCursor":cursor}
    }}})
}

fn update(title: Option<&str>, description: Option<&str>) -> Request {
    Request::Update {
        id: "uuid".into(),
        title: title.map(str::to_owned),
        description: description.map(str::to_owned),
    }
}

#[test]
fn list_posts_one_bounded_page_with_a_sensitive_personal_key() {
    let request = Request::List(Some("cursor+/\"".into()));
    let built = unsent(&request);
    assert_eq!(built.url().as_str(), "https://api.linear.app/graphql");
    assert_eq!(built.method(), reqwest::Method::POST);
    let token = built.headers().get("authorization").unwrap();
    assert_eq!(token, "lin_api_fixture");
    assert!(token.is_sensitive());
    assert_eq!(
        built.headers().get("content-type").unwrap(),
        "application/json"
    );
    let body = payload(&request);
    assert_eq!(body["variables"], json!({"after":"cursor+/\""}));
    let query = body["query"].as_str().unwrap();
    assert!(query.contains("issues(first: 40, after: $after)"));
    assert!(!query.contains("cursor+"));
    assert!(!body.to_string().contains("lin_api_fixture"));
    assert_eq!(
        payload(&Request::List(None))["variables"]["after"],
        Value::Null
    );
}

#[test]
fn invalid_credentials_and_empty_edits_do_not_reach_the_network() {
    for key in ["", "  ", "secret\r\nX-Test: injected"] {
        assert!(prepare(key, &Request::List(None))
            .unwrap_err()
            .contains("key"));
    }
    assert!(prepare("lin_api_fixture", &update(None, None)).is_err());
}

#[test]
fn updates_use_variables_omit_unchanged_fields_and_allow_clearing() {
    let title = "quoted \"$id\"";
    let note = "line one\nline two";
    for (request, input) in [
        (update(Some(title), None), json!({"title":title})),
        (update(None, Some("")), json!({"description":""})),
        (
            update(Some(title), Some(note)),
            json!({"title":title,"description":note}),
        ),
    ] {
        let body = payload(&request);
        let query = body["query"].as_str().unwrap();
        assert!(query.contains("issueUpdate(id: $id, input: $input)"));
        assert!(!query.contains("quoted"));
        assert_eq!(body["variables"], json!({"id":"uuid","input":input}));
    }
}

#[test]
fn lists_map_nullable_fields_and_only_offer_real_next_pages() {
    for (more, expected) in [(true, Some("next")), (false, None)] {
        let result = mock(&Request::List(None), &page(more, Some("next"))).unwrap();
        let Reply::List { issues, next } = result else {
            panic!("list")
        };
        assert_eq!(next.as_deref(), expected);
        assert_eq!(issues.len(), 1);
        let issue = issues.first().unwrap();
        assert_eq!(issue.id, "uuid");
        assert_eq!(issue.identifier, "APP-1");
        assert_eq!(issue.title, "Fix #1");
        assert_eq!(issue.state, "Todo");
        assert!(issue.description.is_empty() && issue.assignee.is_empty());
    }
    let request = Request::List(Some("same".into()));
    for cursor in [None, Some(""), Some("same")] {
        assert!(mock(&request, &page(true, cursor)).is_err());
    }
}

#[test]
fn list_accepts_empty_and_full_pages_but_rejects_excess_rows() {
    let request = Request::List(None);
    let mut body = page(false, None);
    for count in [0, 40] {
        body["data"]["issues"]["nodes"] = Value::Array(vec![node(); count]);
        let reply = mock(&request, &body).unwrap();
        assert!(matches!(reply, Reply::List { issues, next: None } if issues.len() == count));
    }
    body["data"]["issues"]["nodes"] = Value::Array(vec![node(); 41]);
    assert!(mock(&request, &body).is_err());
}

#[test]
fn reports_the_issue_returned_by_successful_updates_only() {
    let request = update(None, Some("text"));
    let mut issue = node();
    issue["description"] = json!("text");
    issue["assignee"] = json!({"name":"Ada"});
    let mut body = json!({"data":{"issueUpdate":{"success":true,"issue":issue}}});
    let Reply::Updated(updated) = mock(&request, &body).unwrap() else {
        panic!("update")
    };
    assert_eq!(updated.description, "text");
    assert_eq!(updated.assignee, "Ada");
    body["data"]["issueUpdate"]["issue"]["id"] = json!("different");
    assert!(mock(&request, &body).is_err());
    assert!(mock(&request, &json!({"data":{"issueUpdate":{"success":false}}})).is_err());
    assert!(mock(&request, &page(false, None)).is_err());
}

#[test]
fn graphql_errors_reject_partial_data_without_showing_the_raw_message() {
    let mut body = page(false, None);
    body["errors"] = json!([{"message":"sensitive echo"}]);
    let error = mock(&Request::List(None), &body).unwrap_err();
    assert!(!error.contains("sensitive"));
    for bad in [
        json!({}),
        json!({"data":null}),
        json!({"data":{"issues":{}}}),
    ] {
        assert!(mock(&Request::List(None), &bad).is_err());
    }
}

#[test]
fn errors_and_unbounded_bodies_are_rejected_without_leaking_server_text() {
    let request = Request::List(None);
    for status in [200, 302, 401, 403, 429, 500] {
        let status = StatusCode::from_u16(status).unwrap();
        let error = read_response(&request, status, b"secret".as_slice()).unwrap_err();
        assert!(!error.contains("secret"));
    }
    let mut large = page(false, None).to_string().into_bytes();
    large.resize(4 * 1024 * 1024, b' ');
    assert!(read_response(&request, StatusCode::OK, large.as_slice()).is_ok());
    large.push(b' ');
    assert!(read_response(&request, StatusCode::OK, large.as_slice()).is_err());
    assert!(read_response(&request, StatusCode::OK, Broken).is_err());
}

struct Broken;

impl io::Read for Broken {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("read failed"))
    }
}
