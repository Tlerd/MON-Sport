#![allow(dead_code)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, Request, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router};
use monsport_api::modules::database::health_pool;
use monsport_api::modules::oauth::OAuthState;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tower::ServiceExt;
use url::form_urlencoded;
use uuid::Uuid;

use crate::common::{Harness, TestResult, at, db_url, session_cookie};

pub const START: &str = "2026-12-01T03:00:00Z";
pub const ORIGIN: &str = "https://monsport.test";
pub const CLIENT: &str = "https://claude.ai/oauth/mcp-oauth-client-metadata";
pub const CALLBACK: &str = "https://claude.ai/api/mcp/auth_callback";
pub const RESOURCE: &str = "https://monsport.test/api/mcp";

pub fn verifier() -> String {
    "v".repeat(43)
}

pub fn challenge() -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier().as_bytes()))
}

pub fn sha(text: &str) -> String {
    hex::encode(Sha256::digest(text.as_bytes()))
}

pub fn cimd() -> Value {
    json!({
        "client_id": CLIENT,
        "client_name": "Claude",
        "redirect_uris": [CALLBACK],
        "token_endpoint_auth_method": "none",
    })
}

#[derive(Clone)]
pub enum StubReply {
    Json(Value),
    Bytes(Vec<u8>),
    Status(u16),
    Redirect,
    Hang,
}

#[derive(Clone)]
struct StubState {
    reply: Arc<Mutex<StubReply>>,
    hits: Arc<Mutex<Vec<String>>>,
}

#[derive(Clone)]
pub struct Stub {
    pub origin: String,
    state: StubState,
}

async fn stub_reply(State(state): State<StubState>, headers: HeaderMap, uri: Uri) -> Response {
    let encoding = headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    if let Ok(mut hits) = state.hits.lock() {
        hits.push(format!("{} {encoding}", uri.path()));
    }
    let reply = state
        .reply
        .lock()
        .map(|r| r.clone())
        .unwrap_or(StubReply::Status(500));
    match reply {
        StubReply::Json(value) => value.to_string().into_response(),
        StubReply::Bytes(bytes) => bytes.into_response(),
        StubReply::Status(code) => StatusCode::from_u16(code)
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
            .into_response(),
        StubReply::Redirect => (
            StatusCode::FOUND,
            [(header::LOCATION, "/elsewhere")],
            cimd().to_string(),
        )
            .into_response(),
        StubReply::Hang => {
            tokio::time::sleep(Duration::from_secs(30)).await;
            cimd().to_string().into_response()
        }
    }
}

impl Stub {
    pub async fn start() -> TestResult<Self> {
        let state = StubState {
            reply: Arc::new(Mutex::new(StubReply::Json(cimd()))),
            hits: Arc::new(Mutex::new(Vec::new())),
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let origin = format!("http://{}", listener.local_addr()?);
        let router = Router::new().fallback(stub_reply).with_state(state.clone());
        tokio::spawn(async move { axum::serve(listener, router).await });
        Ok(Self { origin, state })
    }

    pub fn set(&self, reply: StubReply) {
        if let Ok(mut guard) = self.state.reply.lock() {
            *guard = reply;
        }
    }

    pub fn hits(&self) -> Vec<String> {
        self.state
            .hits
            .lock()
            .map(|h| h.clone())
            .unwrap_or_default()
    }
}

pub struct Raw {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub text: String,
}

impl Raw {
    pub fn header(&self, name: &str) -> &str {
        self.headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
    }

    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or(Value::Null)
    }

    pub fn location(&self) -> TestResult<url::Url> {
        Ok(url::Url::parse(self.header("location"))?)
    }
}

pub fn param(url: &url::Url, name: &str) -> Option<String> {
    url.query_pairs()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

pub async fn raw(
    app: Router,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<String>,
) -> TestResult<Raw> {
    let mut builder = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let request = builder.body(body.map_or_else(Body::empty, Body::from))?;
    let response = app.oneshot(request).await?;
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await?.to_bytes();
    Ok(Raw {
        status,
        headers,
        text: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

pub fn form(pairs: &[(&str, &str)]) -> String {
    form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish()
}

pub fn authorize_path(changes: &[(&str, Option<&str>)]) -> String {
    let challenge = challenge();
    let mut pairs: Vec<(&str, String)> = vec![
        ("response_type", "code".to_owned()),
        ("client_id", CLIENT.to_owned()),
        ("redirect_uri", CALLBACK.to_owned()),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256".to_owned()),
        ("state", "xyz".to_owned()),
        ("scope", "read book offline_access".to_owned()),
        ("resource", RESOURCE.to_owned()),
    ];
    for (name, value) in changes {
        pairs.retain(|(key, _)| key != name);
        if let Some(value) = value {
            pairs.push((name, (*value).to_owned()));
        }
    }
    let query = form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish();
    format!("/api/oauth/authorize?{query}")
}

pub struct World {
    pub h: Harness,
    pub state: AppState,
    pub stub: Stub,
    pub an: Uuid,
    pub bao: Uuid,
    pub binh: Uuid,
    pub admin: Uuid,
}

pub async fn world() -> TestResult<World> {
    let mut h = Harness::new(at(START)?).await?;
    let stub = Stub::start().await?;
    let mut state = AppState::new(h.pool.clone(), health_pool(&db_url(), 1)?, h.clock.clone());
    state.oauth = OAuthState::new(Some(ORIGIN), None);
    state
        .oauth
        .fetcher
        .set_test_origin(Some(stub.origin.clone()));
    h.app = build_router(state.clone());
    let an = h.user("An", "0901234567", "USER", None).await?;
    let bao = h.user("Bảo", "0901234568", "USER", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let admin = h.user("Quản trị", "0900000001", "ADMIN", None).await?;
    Ok(World {
        h,
        state,
        stub,
        an,
        bao,
        binh,
        admin,
    })
}

impl World {
    pub fn cookie(&self, who: Uuid) -> TestResult<String> {
        use monsport_api::modules::database::Clock;
        session_cookie(who, self.h.clock.now())
    }

    pub async fn get(&self, path: &str) -> TestResult<Raw> {
        raw(self.h.app.clone(), "GET", path, &[], None).await
    }

    pub async fn authorize(&self, changes: &[(&str, Option<&str>)]) -> TestResult<Raw> {
        self.get(&authorize_path(changes)).await
    }

    pub async fn request_id(&self, changes: &[(&str, Option<&str>)]) -> TestResult<String> {
        let reply = self.authorize(changes).await?;
        if reply.status != StatusCode::FOUND {
            return Err(format!("authorize gave {} {}", reply.status, reply.text).into());
        }
        param(&reply.location()?, "yeu-cau").ok_or_else(|| "no request id".into())
    }

    pub async fn decide(
        &self,
        who: Option<Uuid>,
        id: &str,
        action: &str,
        body: Value,
        origin: Option<&str>,
    ) -> TestResult<Raw> {
        let path = format!("/api/oauth/requests/{id}/{action}");
        let cookie = who.map(|who| self.cookie(who)).transpose()?;
        let mut headers = vec![("content-type", "application/json")];
        if let Some(cookie) = &cookie {
            headers.push(("cookie", cookie.as_str()));
        }
        if let Some(origin) = origin {
            headers.push(("origin", origin));
        }
        raw(
            self.h.app.clone(),
            "POST",
            &path,
            &headers,
            Some(body.to_string()),
        )
        .await
    }

    pub async fn approve(&self, who: Uuid, id: &str, scopes: &[&str]) -> TestResult<Raw> {
        self.decide(Some(who), id, "approve", json!({ "scopes": scopes }), None)
            .await
    }

    pub async fn code(
        &self,
        who: Uuid,
        changes: &[(&str, Option<&str>)],
        scopes: &[&str],
    ) -> TestResult<String> {
        let id = self.request_id(changes).await?;
        let reply = self.approve(who, &id, scopes).await?;
        let target = reply.json()["redirectTo"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("approve gave {} {}", reply.status, reply.text))?;
        param(&url::Url::parse(&target)?, "code").ok_or_else(|| "no code".into())
    }

    pub async fn token(&self, pairs: &[(&str, &str)]) -> TestResult<Raw> {
        self.token_body(form(pairs)).await
    }

    pub async fn token_body(&self, body: String) -> TestResult<Raw> {
        raw(
            self.h.app.clone(),
            "POST",
            "/api/oauth/token",
            &[("content-type", "application/x-www-form-urlencoded")],
            Some(body),
        )
        .await
    }

    pub async fn exchange(&self, code: &str, changes: &[(&str, &str)]) -> TestResult<Raw> {
        let verifier = verifier();
        let mut pairs = vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", CALLBACK),
            ("client_id", CLIENT),
            ("code_verifier", verifier.as_str()),
            ("resource", RESOURCE),
        ];
        for (name, value) in changes {
            pairs.retain(|(key, _)| key != name);
            pairs.push((name, value));
        }
        self.token(&pairs).await
    }

    pub async fn refresh(&self, token: &str, changes: &[(&str, &str)]) -> TestResult<Raw> {
        let mut pairs = vec![
            ("grant_type", "refresh_token"),
            ("refresh_token", token),
            ("client_id", CLIENT),
            ("resource", RESOURCE),
        ];
        for (name, value) in changes {
            pairs.retain(|(key, _)| key != name);
            pairs.push((name, value));
        }
        self.token(&pairs).await
    }

    pub async fn connect(&self, who: Uuid) -> TestResult<Value> {
        let code = self.code(who, &[], &["read", "book"]).await?;
        let reply = self.exchange(&code, &[]).await?;
        if reply.status != StatusCode::OK {
            return Err(format!("exchange gave {} {}", reply.status, reply.text).into());
        }
        Ok(reply.json())
    }

    pub async fn hand_request(&self, who: Uuid, approved_at: &str) -> TestResult<String> {
        let code = URL_SAFE_NO_PAD.encode(Uuid::new_v4().as_bytes().repeat(2));
        sqlx::query(
            r#"INSERT INTO "OAuthRequest" (id, "clientId", "clientName", "redirectUri", "codeChallenge", scope, resource,
                   "expiresAt", "userId", "grantedScope", "codeHash", "codeExpiresAt", "createdAt")
               VALUES ($1::text::uuid, $2, 'Claude', $3, $4, 'read book', $5,
                   $8::text::timestamptz + interval '10 minutes', $6::text::uuid, 'read book', $7,
                   $8::text::timestamptz + interval '60 seconds', $8::text::timestamptz)"#,
        )
        .bind(Uuid::now_v7().to_string())
        .bind(CLIENT)
        .bind(CALLBACK)
        .bind(challenge())
        .bind(RESOURCE)
        .bind(who.to_string())
        .bind(sha(&code))
        .bind(approved_at)
        .execute(&self.h.pool)
        .await?;
        Ok(code)
    }

    pub async fn seed_connection(&self, who: Uuid, created_at: &str) -> TestResult<Uuid> {
        let id = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "OAuthConnection" (id, "userId", "clientId", "clientName", scope, "accessTokenHash", "accessExpiresAt", "createdAt")
               VALUES ($1::text::uuid, $2::text::uuid, $3, 'Claude', 'READ', $4, $5::text::timestamptz + interval '1 hour', $5::text::timestamptz)"#,
        )
        .bind(id.to_string())
        .bind(who.to_string())
        .bind(CLIENT)
        .bind(sha(&Uuid::new_v4().to_string()))
        .bind(created_at)
        .execute(&self.h.pool)
        .await?;
        Ok(id)
    }
}
