use axum::Json;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Map, Value, json};

use crate::app::AppState;
use crate::shared::booking::Role;

use super::input::type_name;
use super::tools::{self, Caller};

const LATEST: &str = "2025-11-25";
const VERSIONS: [&str; 5] = [
    LATEST,
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
    "2024-10-07",
];
const MAX_BATCH: usize = 100;
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const INTERNAL: i64 = -32603;
const TRANSPORT: i64 = -32000;

pub struct RpcError {
    pub code: i64,
    pub message: String,
}

fn rejected(status: StatusCode, code: i64, message: &str) -> Response {
    let body =
        json!({ "jsonrpc": "2.0", "error": { "code": code, "message": message }, "id": null });
    (status, Json(body)).into_response()
}

fn is_id(value: &Value) -> bool {
    value.is_string() || value.is_i64() || value.is_u64()
}

fn is_message(value: &Value) -> bool {
    let Some(obj) = value.as_object() else {
        return false;
    };
    let only = |keys: &[&str]| obj.keys().all(|k| keys.contains(&k.as_str()));
    if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return false;
    }
    let id_ok = obj.get("id").is_none_or(is_id);
    if let Some(method) = obj.get("method") {
        return method.is_string()
            && id_ok
            && obj.get("params").is_none_or(Value::is_object)
            && only(&["jsonrpc", "id", "method", "params"]);
    }
    if obj.contains_key("result") {
        return obj.contains_key("id")
            && id_ok
            && obj.get("result").is_some_and(Value::is_object)
            && only(&["jsonrpc", "id", "result"]);
    }
    let error = obj.get("error").and_then(Value::as_object);
    id_ok
        && error.is_some_and(|e| {
            e.get("code").is_some_and(|c| c.is_i64())
                && e.get("message").is_some_and(Value::is_string)
        })
        && only(&["jsonrpc", "id", "error"])
}

fn is_initialize(params: Option<&Value>) -> bool {
    let Some(params) = params.and_then(Value::as_object) else {
        return false;
    };
    let client = params.get("clientInfo").and_then(Value::as_object);
    params.get("protocolVersion").is_some_and(Value::is_string)
        && params.get("capabilities").is_some_and(Value::is_object)
        && client.is_some_and(|c| {
            c.get("name").is_some_and(Value::is_string)
                && c.get("version").is_some_and(Value::is_string)
        })
}

fn header_text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

fn check_headers(headers: &HeaderMap) -> Option<Response> {
    let accept = header_text(headers, header::ACCEPT.as_str()).unwrap_or("");
    if !accept.contains("application/json") || !accept.contains("text/event-stream") {
        return Some(rejected(
            StatusCode::NOT_ACCEPTABLE,
            TRANSPORT,
            "Not Acceptable: Client must accept both application/json and text/event-stream",
        ));
    }
    let content = header_text(headers, header::CONTENT_TYPE.as_str()).unwrap_or("");
    let media = content.split(';').next().unwrap_or("").trim();
    (!media.eq_ignore_ascii_case("application/json")).then(|| {
        rejected(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            TRANSPORT,
            "Unsupported Media Type: Content-Type must be application/json",
        )
    })
}

pub async fn respond(
    state: &AppState,
    caller: Caller,
    headers: &HeaderMap,
    body: Value,
) -> Response {
    if let Some(response) = check_headers(headers) {
        return response;
    }
    let messages = match body {
        Value::Array(list) => list,
        other => vec![other],
    };
    if messages.len() > MAX_BATCH {
        let text = format!("Invalid Request: Batch must not exceed {MAX_BATCH} messages");
        return rejected(StatusCode::BAD_REQUEST, INVALID_REQUEST, &text);
    }
    if !messages.iter().all(is_message) {
        let text = "Parse error: Invalid JSON-RPC message";
        return rejected(StatusCode::BAD_REQUEST, PARSE_ERROR, text);
    }
    let initializes = messages.iter().any(|m| {
        m.get("id").is_some() && m["method"] == "initialize" && is_initialize(m.get("params"))
    });
    if initializes && messages.len() > 1 {
        let text = "Invalid Request: Only one initialization request is allowed";
        return rejected(StatusCode::BAD_REQUEST, INVALID_REQUEST, text);
    }
    if !initializes
        && let Some(version) = header_text(headers, "mcp-protocol-version")
        && !VERSIONS.contains(&version)
    {
        let text = format!(
            "Bad Request: Unsupported protocol version: {version} (supported versions: {})",
            VERSIONS.join(", ")
        );
        return rejected(StatusCode::BAD_REQUEST, TRANSPORT, &text);
    }
    let mut replies = Vec::new();
    for message in &messages {
        let (Some(id), Some(method)) = (message.get("id"), message["method"].as_str()) else {
            continue;
        };
        let params = message.get("params").and_then(Value::as_object);
        replies.push(match dispatch(state, &caller, method, params).await {
            Ok(result) => json!({ "result": result, "jsonrpc": "2.0", "id": id }),
            Err(error) => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": error.code, "message": error.message },
            }),
        });
    }
    match replies.len() {
        0 => StatusCode::ACCEPTED.into_response(),
        1 => Json(replies.remove(0)).into_response(),
        _ => Json(Value::Array(replies)).into_response(),
    }
}

fn fail(code: i64, message: impl Into<String>) -> RpcError {
    RpcError {
        code,
        message: message.into(),
    }
}

async fn dispatch(
    state: &AppState,
    caller: &Caller,
    method: &str,
    params: Option<&Map<String, Value>>,
) -> Result<Value, RpcError> {
    let user = caller.role == Role::User;
    match method {
        "initialize" => initialize(user, params),
        "ping" => Ok(json!({})),
        "tools/list" if user => Ok(json!({ "tools": tools::list(caller.scope)? })),
        "tools/call" if user => call(state, caller, params).await,
        _ => Err(fail(METHOD_NOT_FOUND, "Method not found")),
    }
}

fn initialize(user: bool, params: Option<&Map<String, Value>>) -> Result<Value, RpcError> {
    let value = params.cloned().map(Value::Object);
    if !is_initialize(value.as_ref()) {
        return Err(fail(INTERNAL, "Invalid initialize request"));
    }
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(Value::as_str);
    let version = asked.filter(|v| VERSIONS.contains(v)).unwrap_or(LATEST);
    let capability = if user {
        json!({ "listChanged": true })
    } else {
        json!({})
    };
    Ok(json!({
        "protocolVersion": version,
        "capabilities": { "tools": capability },
        "serverInfo": { "name": "monsport", "version": "1.0.0" },
    }))
}

fn invalid_call(expected: &str, field: &str, value: Option<&Value>) -> RpcError {
    let received = type_name(value);
    fail(
        INVALID_PARAMS,
        format!(
            "Invalid tools/call request: [\n  {{\n    \"expected\": \"{expected}\",\n    \"code\": \"invalid_type\",\n    \"path\": [\n      \"params\",\n      \"{field}\"\n    ],\n    \"message\": \"Invalid input: expected {expected}, received {received}\"\n  }}\n]"
        ),
    )
}

async fn call(
    state: &AppState,
    caller: &Caller,
    params: Option<&Map<String, Value>>,
) -> Result<Value, RpcError> {
    let raw_name = params.and_then(|p| p.get("name"));
    let Some(name) = raw_name.and_then(Value::as_str) else {
        return Err(invalid_call("string", "name", raw_name));
    };
    let args = match params.and_then(|p| p.get("arguments")) {
        None => Map::new(),
        Some(Value::Object(map)) => map.clone(),
        other => return Err(invalid_call("record", "arguments", other)),
    };
    tools::call(state, caller, name, &args)
        .await
        .ok_or_else(|| fail(INVALID_PARAMS, format!("Tool {name} not found")))
}

impl From<serde_json::Error> for RpcError {
    fn from(_: serde_json::Error) -> Self {
        fail(INTERNAL, "Internal error")
    }
}
