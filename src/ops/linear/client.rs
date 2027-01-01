//! Personal-key requests to Linear's GraphQL API.
mod http;

use crate::models::services::linear::{Issue, Reply, Request};
use reqwest::{
    blocking::{Client, RequestBuilder},
    header::{HeaderValue, AUTHORIZATION, CONTENT_TYPE},
    StatusCode,
};
use serde::Deserialize;
use serde_json::{json, Map};
use std::io::Read;

const LIST: &str = "query Issues($after: String) { issues(first: 40, after: $after) {
    nodes { id identifier title description state { name } assignee { name } }
    pageInfo { hasNextPage endCursor }
} }";
const UPDATE: &str = "mutation Update($id: String!, $input: IssueUpdateInput!) {
    issueUpdate(id: $id, input: $input) { success
        issue { id identifier title description state { name } assignee { name } } }
}";
const INVALID: &str = "Invalid response from Linear";
const INVALID_KEY: &str = "Check your Linear API key";
const MAX_BYTES: u64 = 4 * 1024 * 1024;

pub(super) fn execute(key: &str, request: &Request) -> Result<Reply, String> {
    send(request, prepare(key, request)?)
}

fn send(request: &Request, builder: RequestBuilder) -> Result<Reply, String> {
    let response = builder.send().map_err(|_error| "Could not reach Linear")?;
    read_response(request, response.status(), response)
}

fn prepare(key: &str, request: &Request) -> Result<RequestBuilder, String> {
    if key.trim().is_empty() {
        return Err(INVALID_KEY.to_owned());
    }
    let mut token = HeaderValue::from_str(key).map_err(|_error| INVALID_KEY)?;
    token.set_sensitive(true);
    let body = request_body(request)?;
    let client = http::client(Client::builder())?;
    Ok(client
        .post("https://api.linear.app/graphql")
        .header(AUTHORIZATION, token)
        .header(CONTENT_TYPE, "application/json")
        .body(body))
}

fn request_body(request: &Request) -> Result<String, String> {
    let (query, variables) = match request {
        Request::List(after) => (LIST, json!({"after":after})),
        Request::Update {
            id,
            title,
            description,
        } => {
            let mut input = Map::new();
            if let Some(title) = title {
                input.insert("title".to_owned(), json!(title));
            }
            if let Some(description) = description {
                input.insert("description".to_owned(), json!(description));
            }
            if input.is_empty() {
                return Err("No changes to save".to_owned());
            }
            (UPDATE, json!({"id":id,"input":input}))
        }
    };
    Ok(json!({"query":query,"variables":variables}).to_string())
}

fn read_response(request: &Request, status: StatusCode, body: impl Read) -> Result<Reply, String> {
    match status {
        StatusCode::OK => {}
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(INVALID_KEY.to_owned()),
        StatusCode::TOO_MANY_REQUESTS => return Err("Linear rate limit reached".to_owned()),
        _ => return Err(format!("Linear returned HTTP {}", status.as_u16())),
    }
    let mut bytes = Vec::new();
    let mut reader = body.take(MAX_BYTES + 1);
    reader
        .read_to_end(&mut bytes)
        .map_err(|_error| "Could not read the Linear response")?;
    if reader.limit() == 0 {
        return Err("Linear response exceeds 4 MiB".to_owned());
    }
    let result: Envelope = serde_json::from_slice(&bytes).map_err(|_error| INVALID)?;
    if result.errors.is_some_and(|errors| !errors.is_empty()) {
        return Err("Linear rejected the request".to_owned());
    }
    let data = result.data.ok_or(INVALID)?;
    match request {
        Request::List(after) => data.issues.ok_or(INVALID)?.page(after.as_deref()),
        Request::Update { id, .. } => data.issue_update.ok_or(INVALID)?.updated(id),
    }
}

#[derive(Deserialize)]
struct Envelope {
    data: Option<Data>,
    errors: Option<Vec<serde::de::IgnoredAny>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    issues: Option<Connection>,
    issue_update: Option<Update>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connection {
    nodes: Vec<Node>,
    page_info: PageInfo,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

impl Connection {
    fn page(self, after: Option<&str>) -> Result<Reply, String> {
        if self.nodes.len() > 40 {
            return Err(INVALID.to_owned());
        }
        let next = if self.page_info.has_next_page {
            let cursor = self.page_info.end_cursor.ok_or(INVALID)?;
            if cursor.is_empty() || Some(cursor.as_str()) == after {
                return Err(INVALID.to_owned());
            }
            Some(cursor)
        } else {
            None
        };
        Ok(Reply::List {
            issues: self.nodes.into_iter().map(Issue::from).collect(),
            next,
        })
    }
}

#[derive(Deserialize)]
struct Update {
    success: bool,
    issue: Option<Node>,
}

impl Update {
    fn updated(self, id: &str) -> Result<Reply, String> {
        if !self.success {
            return Err("Linear did not save the issue".to_owned());
        }
        let issue = self.issue.filter(|issue| issue.id == id).ok_or(INVALID)?;
        Ok(Reply::Updated(issue.into()))
    }
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    identifier: String,
    title: String,
    description: Option<String>,
    state: Named,
    assignee: Option<Named>,
}

impl From<Node> for Issue {
    fn from(node: Node) -> Self {
        Self {
            id: node.id,
            identifier: node.identifier,
            title: node.title,
            description: node.description.unwrap_or_default(),
            state: node.state.name,
            assignee: node.assignee.map_or_default(|user| user.name),
        }
    }
}

#[cfg(test)]
mod tests;
