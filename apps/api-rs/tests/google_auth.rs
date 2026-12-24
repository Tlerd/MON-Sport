mod common;

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use common::{DB_LOCK, FixedClock, PASSWORD, TestResult, at, db_url, session_cookie};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router};
use monsport_api::modules::auth::Passwords;
use monsport_api::modules::auth::google::{
    GoogleConfig, GoogleState, Provider, TestSetup, test_link_user,
};
use monsport_api::modules::database::{health_pool, main_pool};
use monsport_api::modules::otp::{OtpConfig, OtpProvider, OtpState};
use monsport_api::shared::messages::{
    MSG_ACCOUNT_LOCKED, MSG_BAD_CREDENTIALS, MSG_CONSENT, MSG_GOOGLE_SIGNUP_BROKEN,
    MSG_GOOGLE_SIGNUP_MISSING, MSG_INVALID, MSG_NAME, MSG_OTP_WRONG, MSG_PHONE,
    MSG_PHONE_EXISTS_GOOGLE, MSG_PHONE_TAKEN, MSG_SET_PASSWORD_FIRST,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use time::OffsetDateTime;
use tokio::sync::MutexGuard;
use tower::ServiceExt;
use uuid::Uuid;

const CLIENT_ID: &str = "test-google-client-id";
const CLIENT_SECRET: &str = "test-google-client-secret";
const REDIRECT_URI: &str = "http://localhost:3000/api/auth/google/callback";
const AUTHORIZE: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const PHONE: &str = "0901112233";

#[derive(Clone, Default)]
struct TokenStub {
    reply: Arc<Mutex<Option<(StatusCode, Value)>>>,
    requests: Arc<Mutex<Vec<String>>>,
}

async fn token(State(stub): State<TokenStub>, body: String) -> impl IntoResponse {
    if let Ok(mut requests) = stub.requests.lock() {
        requests.push(body);
    }
    let reply = stub.reply.lock().ok().and_then(|reply| reply.clone());
    let (status, body) = reply.unwrap_or((StatusCode::BAD_REQUEST, json!({})));
    (status, axum::Json(body))
}

struct Sent {
    status: StatusCode,
    location: String,
    cookies: Vec<String>,
    retry_after: Option<String>,
    body: Value,
}

impl Sent {
    fn cookie(&self, name: &str) -> TestResult<String> {
        let prefix = format!("{name}=");
        let found = self.cookies.iter().find_map(|cookie| {
            let pair = cookie.split(';').next().unwrap_or_default();
            (pair.starts_with(&prefix) && pair.len() > prefix.len()).then(|| pair.to_owned())
        });
        Ok(found.ok_or(format!("no cookie {name}: {:?}", self.cookies))?)
    }

    fn clears(&self, name: &str) -> bool {
        self.cookies.iter().any(|cookie| {
            cookie.starts_with(&format!("{name}=;")) && cookie.contains("Thu, 01 Jan 1970")
        })
    }
}

struct Flow {
    cookie: String,
    state: String,
    nonce: String,
    challenge: String,
}

struct World {
    _lock: MutexGuard<'static, ()>,
    pool: PgPool,
    clock: Arc<FixedClock>,
    app: Router,
    google: GoogleState,
    stub: TokenStub,
    provider: Provider,
}

fn config() -> GoogleConfig {
    GoogleConfig {
        enabled: true,
        client_id: CLIENT_ID.to_owned(),
        client_secret: CLIENT_SECRET.to_owned(),
        redirect_uri: REDIRECT_URI.to_owned(),
    }
}

fn id_token(header: &Value, claims: &Value) -> String {
    let header = URL_SAFE_NO_PAD.encode(header.to_string());
    let claims = URL_SAFE_NO_PAD.encode(claims.to_string());
    format!("{header}.{claims}.c2ln")
}

fn claims(sub: &str, nonce: &str) -> Value {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    json!({
        "iss": "https://accounts.google.com",
        "aud": CLIENT_ID,
        "sub": sub,
        "nonce": nonce,
        "iat": now,
        "exp": now + 3600,
        "email": "chi@example.com",
        "email_verified": true,
        "name": "Chi Google",
    })
}

fn token_reply(id_token: &str) -> Value {
    json!({ "access_token": "a", "token_type": "Bearer", "expires_in": 3599, "id_token": id_token })
}

impl World {
    async fn new() -> TestResult<Self> {
        Self::with_otp(OtpConfig {
            provider: OtpProvider::Dev,
            daily_cap: 200.0,
        })
        .await
    }

    async fn without_otp() -> TestResult<Self> {
        Self::with_otp(OtpConfig::default()).await
    }

    async fn with_otp(otp: OtpConfig) -> TestResult<Self> {
        let lock = DB_LOCK.lock().await;
        let pool = main_pool(&db_url(), 8)?;
        sqlx::query(r#"TRUNCATE "PhoneOtp", "AuthThrottle", "DevOtpOutbox", "User" CASCADE"#)
            .execute(&pool)
            .await?;
        let stub = TokenStub::default();
        let routes = Router::new()
            .route("/token", post(token))
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        tokio::spawn(async move { axum::serve(listener, routes).await });
        let provider = Provider {
            issuer: "https://accounts.google.com".to_owned(),
            authorization_endpoint: AUTHORIZE.to_owned(),
            token_endpoint: format!("http://{address}/token"),
            id_token_signing_alg_values_supported: json!(["RS256"]),
            authorization_response_iss_parameter_supported: Value::Null,
        };
        let google = GoogleState::new(GoogleConfig::default());
        google.set_test_setup(Some(TestSetup {
            config: config(),
            provider: Some(provider.clone()),
            discovery_url: None,
        }));
        let clock = Arc::new(FixedClock::new(at("2026-10-17T10:00:00+07:00")?));
        let mut state = AppState::new(pool.clone(), health_pool(&db_url(), 1)?, clock.clone());
        state.google = google.clone();
        state.otp = OtpState::new(otp);
        Ok(Self {
            _lock: lock,
            pool,
            clock,
            app: build_router(state),
            google,
            stub,
            provider,
        })
    }

    async fn send(
        &self,
        method: &str,
        path: &str,
        cookie: &str,
        body: Option<Value>,
    ) -> TestResult<Sent> {
        let mut builder = Request::builder()
            .method(method)
            .uri(path)
            .header(header::COOKIE, cookie);
        let body = match body {
            Some(body) => {
                builder = builder.header(header::CONTENT_TYPE, "application/json");
                Body::from(serde_json::to_vec(&body)?)
            }
            None => Body::empty(),
        };
        let response = self.app.clone().oneshot(builder.body(body)?).await?;
        let status = response.status();
        let text = |name| {
            response
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned)
        };
        let location = text(header::LOCATION).unwrap_or_default();
        let retry_after = text(header::RETRY_AFTER);
        let cookies = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok().map(str::to_owned))
            .collect();
        let bytes = response.into_body().collect().await?.to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Ok(Sent {
            status,
            location,
            cookies,
            retry_after,
            body,
        })
    }

    async fn get(&self, path: &str, cookie: &str) -> TestResult<Sent> {
        self.send("GET", path, cookie, None).await
    }

    async fn post(&self, path: &str, cookie: &str, body: Value) -> TestResult<Sent> {
        self.send("POST", path, cookie, Some(body)).await
    }

    fn read_flow(&self, url: &str, sent: &Sent) -> TestResult<Flow> {
        let url = url::Url::parse(url)?;
        assert_eq!(&url.as_str()[..AUTHORIZE.len()], AUTHORIZE);
        let value = |name: &str| -> TestResult<String> {
            let found = url.query_pairs().find(|(key, _)| key == name);
            Ok(found.ok_or(format!("no {name}"))?.1.into_owned())
        };
        assert_eq!(value("client_id")?, CLIENT_ID);
        assert_eq!(value("redirect_uri")?, REDIRECT_URI);
        assert_eq!(value("response_type")?, "code");
        assert_eq!(value("scope")?, "openid email profile");
        assert_eq!(value("code_challenge_method")?, "S256");
        Ok(Flow {
            cookie: sent.cookie("google_flow")?,
            state: value("state")?,
            nonce: value("nonce")?,
            challenge: value("code_challenge")?,
        })
    }

    async fn start(&self) -> TestResult<Flow> {
        let sent = self.get("/api/auth/google/start", "").await?;
        assert_eq!(sent.status, StatusCode::FOUND);
        self.read_flow(&sent.location, &sent)
    }

    async fn callback(&self, flow: &Flow, claims: &Value, cookie: &str) -> TestResult<Sent> {
        let reply = token_reply(&id_token(&json!({ "alg": "RS256" }), claims));
        self.answer(StatusCode::OK, reply)?;
        let path = format!(
            "/api/auth/google/callback?state={}&code=the-code",
            flow.state
        );
        self.get(&path, &format!("{}; {cookie}", flow.cookie)).await
    }

    fn answer(&self, status: StatusCode, body: Value) -> TestResult {
        *self.stub.reply.lock().map_err(|_| "lock")? = Some((status, body));
        Ok(())
    }

    async fn sign_in(&self, sub: &str) -> TestResult<Sent> {
        let flow = self.start().await?;
        self.callback(&flow, &claims(sub, &flow.nonce), "").await
    }

    async fn user(&self, phone: &str, sub: Option<&str>, password: bool) -> TestResult<Uuid> {
        let id = Uuid::now_v7();
        let hash = match password {
            true => Some(
                Passwords::new()
                    .hash(PASSWORD)
                    .await
                    .map_err(|_| "hash failed")?,
            ),
            false => None,
        };
        sqlx::query(
            r#"INSERT INTO "User" (id, name, phone, "passwordHash", "googleSub", "phoneVerifiedAt")
               VALUES ($1::text::uuid, 'An', $2, $3, $4, CASE WHEN $3::text IS NULL THEN now() END)"#,
        )
        .bind(id.to_string())
        .bind(phone)
        .bind(hash)
        .bind(sub)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    async fn google_sub(&self, id: Uuid) -> TestResult<Option<String>> {
        Ok(
            sqlx::query_scalar(r#"SELECT "googleSub" FROM "User" WHERE id = $1::text::uuid"#)
                .bind(id.to_string())
                .fetch_one(&self.pool)
                .await?,
        )
    }

    async fn code(&self, phone: &str) -> TestResult<String> {
        Ok(sqlx::query_scalar(
            r#"SELECT code::text FROM "DevOtpOutbox" WHERE phone = $1 ORDER BY id DESC LIMIT 1"#,
        )
        .bind(phone)
        .fetch_one(&self.pool)
        .await?)
    }

    fn session(&self, id: Uuid) -> TestResult<String> {
        session_cookie(id, OffsetDateTime::now_utc().replace_year(2026)?)
    }
}

fn message(sent: &Sent) -> &str {
    sent.body["message"].as_str().unwrap_or_default()
}

fn signup(phone: &str) -> Value {
    json!({ "purpose": "google_signup", "phone": phone, "consent": true })
}

fn complete(phone: &str, code: &str) -> Value {
    json!({ "name": "  Chi  ", "phone": phone, "code": code, "consent": true })
}

#[tokio::test]
async fn ac_1_a_new_google_user_signs_up_with_a_phone_and_a_code() -> TestResult {
    let world = World::new().await?;
    let flow = world.start().await?;
    let sent = world
        .callback(&flow, &claims("g-111", &flow.nonce), "")
        .await?;
    assert_eq!(sent.status, StatusCode::FOUND);
    assert_eq!(sent.location, "/?google=complete");
    assert!(sent.clears("google_flow"));
    let pending = sent.cookie("google_pending")?;

    let request = world.stub.requests.lock().map_err(|_| "lock")?.clone();
    let form: Vec<(String, String)> = url::form_urlencoded::parse(request[0].as_bytes())
        .into_owned()
        .collect();
    let field = |name: &str| {
        let found = form.iter().find(|(key, _)| key == name);
        found.map(|(_, value)| value.clone()).unwrap_or_default()
    };
    assert_eq!(field("grant_type"), "authorization_code");
    assert_eq!(field("code"), "the-code");
    assert_eq!(field("redirect_uri"), REDIRECT_URI);
    assert_eq!(field("client_id"), CLIENT_ID);
    assert_eq!(field("client_secret"), CLIENT_SECRET);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(field("code_verifier").as_bytes()));
    assert_eq!(challenge, flow.challenge);

    let view = world.get("/api/auth/google/pending", &pending).await?;
    assert_eq!(
        view.body,
        json!({ "name": "Chi Google", "email": "chi@example.com", "otpRequired": true })
    );

    let otp = world
        .post("/api/auth/google/otp", &pending, signup(PHONE))
        .await?;
    assert_eq!(otp.status, StatusCode::OK);
    assert_eq!(otp.body, json!({ "resendAfter": 60 }));
    let code = world.code(PHONE).await?;

    let wrong = if code == "000000" { "111111" } else { "000000" };
    let refused = world
        .post(
            "/api/auth/google/complete",
            &pending,
            complete(PHONE, wrong),
        )
        .await?;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&refused), MSG_OTP_WRONG);

    let done = world
        .post(
            "/api/auth/google/complete",
            &pending,
            complete(PHONE, &code),
        )
        .await?;
    assert_eq!(done.status, StatusCode::CREATED, "{}", done.body);
    assert_eq!(done.body["name"], "Chi");
    assert_eq!(done.body["role"], "USER");
    assert_eq!(done.body["consentRequired"], false);
    assert!(done.clears("google_pending"));
    let session = done.cookie("session")?;

    let me = world.get("/api/auth/me", &session).await?;
    assert_eq!(me.body["id"], done.body["id"]);
    let row: (String, String, bool) = sqlx::query_as(
        r#"SELECT "googleSub", email, "phoneVerifiedAt" IS NOT NULL FROM "User" WHERE phone = $1"#,
    )
    .bind(PHONE)
    .fetch_one(&world.pool)
    .await?;
    assert_eq!(
        row,
        ("g-111".to_owned(), "chi@example.com".to_owned(), true)
    );
    Ok(())
}

#[tokio::test]
async fn ac_2_a_linked_user_signs_in_and_a_locked_one_does_not() -> TestResult {
    let world = World::new().await?;
    let id = world.user(PHONE, Some("g-111"), false).await?;
    let sent = world.sign_in("g-111").await?;
    assert_eq!(sent.location, "/");
    let me = world.get("/api/auth/me", &sent.cookie("session")?).await?;
    assert_eq!(me.body["id"], id.to_string());

    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now()"#)
        .execute(&world.pool)
        .await?;
    let sent = world.sign_in("g-111").await?;
    assert_eq!(sent.location, "/?google_error=locked");
    assert!(sent.cookie("session").is_err());
    Ok(())
}

#[tokio::test]
async fn ac_42_a_linked_user_with_an_unverified_phone_verifies_it_with_a_code() -> TestResult {
    let world = World::new().await?;
    world.user(PHONE, Some("g-222"), true).await?;
    let sent = world.sign_in("g-222").await?;
    assert_eq!(sent.location, "/?google=verify");
    assert!(sent.cookie("session").is_err());
    let verify = sent.cookie("google_verify")?;

    let otp = world
        .post(
            "/api/auth/google/otp",
            &verify,
            json!({ "purpose": "google_verify" }),
        )
        .await?;
    assert_eq!(otp.status, StatusCode::OK);
    let code = world.code(PHONE).await?;
    let done = world
        .post("/api/auth/google/verify", &verify, json!({ "code": code }))
        .await?;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert!(done.clears("google_verify"));
    done.cookie("session")?;
    let verified: bool =
        sqlx::query_scalar(r#"SELECT "phoneVerifiedAt" IS NOT NULL FROM "User" WHERE phone = $1"#)
            .bind(PHONE)
            .fetch_one(&world.pool)
            .await?;
    assert!(verified);

    let again = world
        .post("/api/auth/google/verify", &verify, json!({ "code": code }))
        .await?;
    assert_eq!(again.status, StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn ac_4_a_password_user_links_and_unlinks_google() -> TestResult {
    let world = World::new().await?;
    let id = world.user(PHONE, None, true).await?;
    let session = world.session(id)?;

    let wrong = world
        .post(
            "/api/auth/google/link-start",
            &session,
            json!({ "password": "not-it" }),
        )
        .await?;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    assert_eq!(message(&wrong), MSG_BAD_CREDENTIALS);

    let sent = world
        .post(
            "/api/auth/google/link-start",
            &session,
            json!({ "password": PASSWORD }),
        )
        .await?;
    assert_eq!(sent.status, StatusCode::OK, "{}", sent.body);
    let url = sent.body["url"].as_str().ok_or("no url")?.to_owned();
    let flow = world.read_flow(&url, &sent)?;

    let other = world
        .callback(&flow, &claims("g-333", &flow.nonce), "")
        .await?;
    assert_eq!(other.location, "/?google_error=session");
    assert_eq!(world.google_sub(id).await?, None);

    let linked = world
        .callback(&flow, &claims("g-333", &flow.nonce), &session)
        .await?;
    assert_eq!(linked.location, "/");
    assert_eq!(world.google_sub(id).await?.as_deref(), Some("g-333"));
    let taken = world
        .callback(&flow, &claims("g-444", &flow.nonce), &session)
        .await?;
    assert_eq!(taken.location, "/?google_error=taken");

    let gone = world
        .post("/api/auth/google/unlink", &session, json!({}))
        .await?;
    assert_eq!(gone.status, StatusCode::OK);
    assert_eq!(gone.body, json!({ "ok": true }));
    assert_eq!(world.google_sub(id).await?, None);

    sqlx::query(r#"UPDATE "User" SET "passwordHash" = NULL, "googleSub" = 'g-333'"#)
        .execute(&world.pool)
        .await?;
    let refused = world
        .post("/api/auth/google/unlink", &session, json!({}))
        .await?;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&refused), MSG_SET_PASSWORD_FIRST);
    assert_eq!(world.google_sub(id).await?.as_deref(), Some("g-333"));
    Ok(())
}

#[tokio::test]
async fn ac_9_a_callback_with_a_wrong_state_or_an_error_opens_no_session() -> TestResult {
    let world = World::new().await?;
    let flow = world.start().await?;
    for (query, error) in [
        ("state=other&code=c", "state"),
        ("code=c", "state"),
        ("state=&code=c", "state"),
        ("error=access_denied", "access_denied"),
        ("error=anything", "unknown"),
        ("error=state&error=state", "unknown"),
    ] {
        let path = format!("/api/auth/google/callback?{query}");
        let sent = world.get(&path, &flow.cookie).await?;
        assert_eq!(sent.location, format!("/?google_error={error}"), "{query}");
        assert!(sent.clears("google_flow"), "{query}");
    }
    let repeated = format!(
        "/api/auth/google/callback?state={0}&state={0}&code=c",
        flow.state
    );
    let sent = world.get(&repeated, &flow.cookie).await?;
    assert_eq!(sent.location, "/?google_error=state");
    let no_code = format!("/api/auth/google/callback?state={}", flow.state);
    let sent = world.get(&no_code, &flow.cookie).await?;
    assert_eq!(sent.location, "/?google_error=token");
    let other_issuer = format!(
        "/api/auth/google/callback?state={}&code=c&iss=https%3A%2F%2Fevil.example",
        flow.state
    );
    let sent = world.get(&other_issuer, &flow.cookie).await?;
    assert_eq!(sent.location, "/?google_error=token");
    let ok = format!("/api/auth/google/callback?state={}&code=c", flow.state);
    let tampered = format!("{}x", flow.cookie);
    let sent = world.get(&ok, &tampered).await?;
    assert_eq!(sent.location, "/?google_error=state");
    world.clock.set(at("2026-10-17T10:10:00+07:00")?);
    let sent = world.get(&ok, &flow.cookie).await?;
    assert_eq!(sent.location, "/?google_error=state");
    assert!(world.stub.requests.lock().map_err(|_| "lock")?.is_empty());
    Ok(())
}

#[tokio::test]
async fn ac_10_a_wrong_id_token_or_token_reply_opens_no_session() -> TestResult {
    let world = World::new().await?;
    world.user(PHONE, Some("g-111"), false).await?;
    let flow = world.start().await?;
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let rs256 = json!({ "alg": "RS256" });
    let changed = |key: &str, value: Value| {
        let mut claims = claims("g-111", &flow.nonce);
        claims[key] = value;
        claims
    };
    let without = |key: &str| {
        let mut claims = claims("g-111", &flow.nonce);
        if let Some(object) = claims.as_object_mut() {
            object.remove(key);
        }
        claims
    };
    let bad_tokens = [
        id_token(&rs256, &changed("aud", json!("other-client"))),
        id_token(&rs256, &changed("aud", json!([CLIENT_ID, "other"]))),
        id_token(&rs256, &changed("nonce", json!("other"))),
        id_token(&rs256, &changed("iss", json!("https://evil.example"))),
        id_token(&rs256, &changed("exp", json!(now - 60))),
        id_token(&rs256, &changed("exp", json!("tomorrow"))),
        id_token(&rs256, &changed("nbf", json!(now + 600))),
        id_token(&rs256, &changed("sub", json!(""))),
        id_token(&rs256, &changed("sub", json!(5))),
        id_token(&rs256, &without("exp")),
        id_token(&rs256, &without("iat")),
        id_token(&rs256, &without("nonce")),
        id_token(&json!({ "alg": "none" }), &claims("g-111", &flow.nonce)),
        id_token(
            &json!({ "alg": "RS256", "crit": ["x"] }),
            &claims("g-111", &flow.nonce),
        ),
        "not-a-jwt".to_owned(),
    ];
    let good = id_token(&rs256, &claims("g-111", &flow.nonce));
    let mut replies: Vec<(StatusCode, Value)> = bad_tokens
        .iter()
        .map(|token| (StatusCode::OK, token_reply(token)))
        .collect();
    replies.push((StatusCode::BAD_REQUEST, token_reply(&good)));
    replies.push((
        StatusCode::OK,
        json!({ "token_type": "Bearer", "id_token": good }),
    ));
    replies.push((
        StatusCode::OK,
        json!({ "access_token": "a", "token_type": "mac", "id_token": good }),
    ));
    replies.push((
        StatusCode::OK,
        json!({ "access_token": "a", "token_type": "Bearer" }),
    ));

    let path = format!("/api/auth/google/callback?state={}&code=c", flow.state);
    for (index, (status, body)) in replies.into_iter().enumerate() {
        world.answer(status, body)?;
        let sent = world.get(&path, &flow.cookie).await?;
        assert_eq!(sent.location, "/?google_error=token", "reply {index}");
        assert!(sent.cookie("session").is_err(), "reply {index}");
    }

    world.answer(StatusCode::OK, token_reply(&good))?;
    let sent = world.get(&path, &flow.cookie).await?;
    assert_eq!(sent.location, "/");
    Ok(())
}

#[tokio::test]
async fn ac_13_an_unverified_email_is_not_kept() -> TestResult {
    let world = World::new().await?;
    let flow = world.start().await?;
    let mut unverified = claims("g-111", &flow.nonce);
    unverified["email_verified"] = json!(false);
    let sent = world.callback(&flow, &unverified, "").await?;
    let view = world
        .get("/api/auth/google/pending", &sent.cookie("google_pending")?)
        .await?;
    assert_eq!(view.body["email"], Value::Null);
    Ok(())
}

#[tokio::test]
async fn ac_32_the_signup_routes_refuse_a_missing_cookie_bad_input_and_a_taken_phone() -> TestResult
{
    let world = World::new().await?;
    world.user("0901234567", None, true).await?;
    let none = world
        .post("/api/auth/google/otp", "", signup(PHONE))
        .await?;
    assert_eq!(message(&none), MSG_GOOGLE_SIGNUP_MISSING);
    let none = world
        .post("/api/auth/google/complete", "", complete(PHONE, "123456"))
        .await?;
    assert_eq!(message(&none), MSG_GOOGLE_SIGNUP_BROKEN);
    let none = world.get("/api/auth/google/pending", "").await?;
    assert_eq!(none.status, StatusCode::NOT_FOUND);

    let pending = world.sign_in("g-111").await?.cookie("google_pending")?;
    for (body, expected) in [
        (json!({}), MSG_INVALID),
        (json!({ "purpose": "google_link" }), MSG_INVALID),
        (
            json!({ "purpose": "google_signup", "phone": 5, "consent": true }),
            MSG_INVALID,
        ),
        (signup("123"), MSG_PHONE),
        (
            json!({ "purpose": "google_signup", "phone": PHONE }),
            MSG_CONSENT,
        ),
    ] {
        let sent = world
            .post("/api/auth/google/otp", &pending, body.clone())
            .await?;
        assert_eq!(sent.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(message(&sent), expected, "{body}");
    }
    for (body, expected) in [
        (json!({}), MSG_NAME),
        (json!({ "name": "  " }), MSG_NAME),
        (json!({ "name": "x".repeat(101) }), MSG_NAME),
        (complete("123", "123456"), MSG_PHONE),
        (complete(PHONE, "12345"), MSG_INVALID),
    ] {
        let sent = world
            .post("/api/auth/google/complete", &pending, body.clone())
            .await?;
        assert_eq!(sent.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(message(&sent), expected, "{body}");
    }

    let taken = world
        .post("/api/auth/google/otp", &pending, signup("0901234567"))
        .await?;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    assert_eq!(message(&taken), MSG_PHONE_EXISTS_GOOGLE);
    let taken = world
        .post(
            "/api/auth/google/complete",
            &pending,
            complete("0901234567", "123456"),
        )
        .await?;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    assert_eq!(message(&taken), MSG_PHONE_EXISTS_GOOGLE);

    world
        .post("/api/auth/google/otp", &pending, signup(PHONE))
        .await?;
    let code = world.code(PHONE).await?;
    world.user(PHONE, None, true).await?;
    let raced = world
        .post(
            "/api/auth/google/complete",
            &pending,
            complete(PHONE, &code),
        )
        .await?;
    assert_eq!(raced.status, StatusCode::CONFLICT);
    assert!(
        [MSG_PHONE_EXISTS_GOOGLE, MSG_PHONE_TAKEN].contains(&message(&raced)),
        "{}",
        raced.body
    );
    Ok(())
}

#[tokio::test]
async fn ac_39_the_sixth_code_request_of_one_google_account_is_refused() -> TestResult {
    let world = World::new().await?;
    let pending = world.sign_in("g-111").await?.cookie("google_pending")?;
    for n in 0..5 {
        let sent = world
            .post(
                "/api/auth/google/otp",
                &pending,
                signup(&format!("090111220{n}")),
            )
            .await?;
        assert_eq!(sent.status, StatusCode::OK, "{}", sent.body);
    }
    let refused = world
        .post("/api/auth/google/otp", &pending, signup(PHONE))
        .await?;
    assert_eq!(refused.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(refused.body["retryAfter"], 3600);
    assert_eq!(refused.retry_after.as_deref(), Some("3600"));
    let blocked = world
        .post(
            "/api/auth/google/complete",
            &pending,
            complete(PHONE, "123456"),
        )
        .await?;
    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
    Ok(())
}

#[tokio::test]
async fn ac_45_a_locked_user_cannot_verify() -> TestResult {
    let world = World::new().await?;
    world.user(PHONE, Some("g-222"), true).await?;
    let verify = world.sign_in("g-222").await?.cookie("google_verify")?;
    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now()"#)
        .execute(&world.pool)
        .await?;
    for (path, body) in [
        (
            "/api/auth/google/otp",
            json!({ "purpose": "google_verify" }),
        ),
        ("/api/auth/google/verify", json!({ "code": "123456" })),
    ] {
        let sent = world.post(path, &verify, body).await?;
        assert_eq!(sent.status, StatusCode::FORBIDDEN, "{path}");
        assert_eq!(message(&sent), MSG_ACCOUNT_LOCKED);
    }
    Ok(())
}

#[tokio::test]
async fn ac_google_callback_survives_auth_event_failure() -> TestResult {
    let world = World::new().await?;
    let id = world.user(PHONE, Some("g-111"), false).await?;

    sqlx::query(
        r#"CREATE OR REPLACE FUNCTION test_fail_auth_event() RETURNS trigger AS $$
           BEGIN
             RAISE EXCEPTION 'simulated AuthEvent failure';
           END;
           $$ LANGUAGE plpgsql"#,
    )
    .execute(&world.pool)
    .await?;
    sqlx::query(
        r#"CREATE TRIGGER test_fail_auth_event_trg
           BEFORE INSERT ON "AuthEvent"
           FOR EACH ROW EXECUTE FUNCTION test_fail_auth_event()"#,
    )
    .execute(&world.pool)
    .await?;

    let sent_res = world.sign_in("g-111").await;

    let _ = sqlx::query(r#"DROP TRIGGER IF EXISTS test_fail_auth_event_trg ON "AuthEvent""#)
        .execute(&world.pool)
        .await;
    let _ = sqlx::query(r#"DROP FUNCTION IF EXISTS test_fail_auth_event()"#)
        .execute(&world.pool)
        .await;

    let sent = sent_res?;
    assert_eq!(sent.status, StatusCode::FOUND);
    assert_eq!(sent.location, "/");
    assert!(sent.clears("google_flow"));
    let session = sent.cookie("session")?;
    let me = world.get("/api/auth/me", &session).await?;
    assert_eq!(me.body["id"], id.to_string());
    Ok(())
}

#[tokio::test]
async fn ac_google_link_rejects_revoked_session_and_locked_or_deleted_update() -> TestResult {
    let world = World::new().await?;
    let id = world.user(PHONE, None, true).await?;
    let issued_at = OffsetDateTime::now_utc().replace_year(2026)?;
    let session = session_cookie(id, issued_at)?;

    let sent = world
        .post(
            "/api/auth/google/link-start",
            &session,
            json!({ "password": PASSWORD }),
        )
        .await?;
    assert_eq!(sent.status, StatusCode::OK, "{}", sent.body);
    let url = sent.body["url"].as_str().ok_or("no url")?.to_owned();
    let flow = world.read_flow(&url, &sent)?;

    let valid_from_ms = common::ms_of(issued_at)? + 1000;
    sqlx::query(
        r#"UPDATE "User"
           SET "sessionsValidFrom" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid"#,
    )
    .bind(id.to_string())
    .bind(valid_from_ms)
    .execute(&world.pool)
    .await?;

    let rejected = world
        .callback(&flow, &claims("g-revoked", &flow.nonce), &session)
        .await?;
    assert_eq!(rejected.location, "/?google_error=session");
    assert_eq!(world.google_sub(id).await?, None);

    sqlx::query(r#"UPDATE "User" SET "sessionsValidFrom" = NULL, "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(id.to_string())
        .execute(&world.pool)
        .await?;
    assert!(!test_link_user(&world.pool, &id.to_string(), "g-locked").await?);
    assert_eq!(world.google_sub(id).await?, None);

    sqlx::query(
        r#"UPDATE "User" SET "lockedAt" = NULL, "deletedAt" = now() WHERE id = $1::text::uuid"#,
    )
    .bind(id.to_string())
    .execute(&world.pool)
    .await?;
    assert!(!test_link_user(&world.pool, &id.to_string(), "g-deleted").await?);
    assert_eq!(world.google_sub(id).await?, None);

    Ok(())
}

#[tokio::test]
async fn ac_19_every_google_route_is_404_when_google_is_off() -> TestResult {
    let world = World::new().await?;
    let on = world.get("/api/auth/providers", "").await?;
    assert_eq!(on.body, json!({ "google": true }));
    world.google.set_test_setup(None);
    let off = world.get("/api/auth/providers", "").await?;
    assert_eq!(off.body, json!({ "google": false }));
    for (method, path) in [
        ("GET", "/api/auth/google/start"),
        ("GET", "/api/auth/google/callback"),
        ("GET", "/api/auth/google/pending"),
        ("POST", "/api/auth/google/link-start"),
        ("POST", "/api/auth/google/otp"),
        ("POST", "/api/auth/google/complete"),
        ("POST", "/api/auth/google/verify"),
        ("POST", "/api/auth/google/unlink"),
    ] {
        let sent = world.send(method, path, "", None).await?;
        assert_eq!(sent.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(message(&sent), "Not Found", "{path}");
        assert!(sent.cookies.is_empty(), "{path}");
    }
    Ok(())
}

#[tokio::test]
async fn ac_19a_a_failed_discovery_shows_a_config_error_and_is_tried_again() -> TestResult {
    let world = World::new().await?;
    let id = world.user(PHONE, None, true).await?;
    let closed = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/discovery", closed.local_addr()?);
    drop(closed);
    world.google.set_test_setup(Some(TestSetup {
        config: config(),
        provider: None,
        discovery_url: Some(url),
    }));
    let start = world.get("/api/auth/google/start", "").await?;
    assert_eq!(start.location, "/?google_error=config");
    let link = world
        .post(
            "/api/auth/google/link-start",
            &world.session(id)?,
            json!({ "password": PASSWORD }),
        )
        .await?;
    assert_eq!(link.status, StatusCode::SERVICE_UNAVAILABLE);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let metadata = json!({
        "issuer": "https://accounts.google.com",
        "authorization_endpoint": AUTHORIZE,
        "token_endpoint": world.provider.token_endpoint,
    });
    let hits = Arc::new(Mutex::new(0));
    let counted = hits.clone();
    let routes = Router::new().route(
        "/discovery",
        axum::routing::get(move || {
            let (metadata, counted) = (metadata.clone(), counted.clone());
            async move {
                let first = counted.lock().map(|mut hits| {
                    *hits += 1;
                    *hits == 1
                });
                let status = match first {
                    Ok(true) => StatusCode::INTERNAL_SERVER_ERROR,
                    _ => StatusCode::OK,
                };
                (status, axum::Json(metadata))
            }
        }),
    );
    tokio::spawn(async move { axum::serve(listener, routes).await });
    world.google.set_test_setup(Some(TestSetup {
        config: config(),
        provider: None,
        discovery_url: Some(format!("http://{address}/discovery")),
    }));
    let start = world.get("/api/auth/google/start", "").await?;
    assert_eq!(start.location, "/?google_error=config");
    world.start().await?;
    world.start().await?;
    assert_eq!(*hits.lock().map_err(|_| "lock")?, 2);
    Ok(())
}

#[tokio::test]
async fn ac_2_pending_reports_otp_required_false_and_providers_true_without_otp() -> TestResult {
    let world = World::without_otp().await?;
    let providers = world.get("/api/auth/providers", "").await?;
    assert_eq!(providers.status, StatusCode::OK);
    assert_eq!(providers.body, json!({ "google": true }));

    let sent = world.sign_in("g-no-otp-1").await?;
    assert_eq!(sent.status, StatusCode::FOUND);
    assert_eq!(sent.location, "/?google=complete");
    let pending = sent.cookie("google_pending")?;
    let view = world.get("/api/auth/google/pending", &pending).await?;
    assert_eq!(view.status, StatusCode::OK);
    assert_eq!(
        view.body,
        json!({ "name": "Chi Google", "email": "chi@example.com", "otpRequired": false })
    );
    Ok(())
}

#[tokio::test]
async fn ac_3_signup_without_otp_creates_user_with_phone_verified_null() -> TestResult {
    let world = World::without_otp().await?;
    let sent = world.sign_in("g-no-otp-2").await?;
    let pending = sent.cookie("google_pending")?;
    let done = world
        .post(
            "/api/auth/google/complete",
            &pending,
            json!({ "name": "  Chi  ", "phone": PHONE, "consent": true }),
        )
        .await?;
    assert_eq!(done.status, StatusCode::CREATED, "{}", done.body);
    assert_eq!(done.body["name"], "Chi");
    assert_eq!(done.body["role"], "USER");
    assert_eq!(done.body["consentRequired"], false);
    assert!(done.clears("google_pending"));
    let session = done.cookie("session")?;
    let me = world.get("/api/auth/me", &session).await?;
    assert_eq!(me.body["id"], done.body["id"]);

    let row: (Option<String>, Option<String>, Option<String>, bool, bool) = sqlx::query_as(
        r#"SELECT "googleSub", email, "passwordHash", "consentAt" IS NOT NULL, "phoneVerifiedAt" IS NULL
           FROM "User" WHERE phone = $1"#,
    )
    .bind(PHONE)
    .fetch_one(&world.pool)
    .await?;
    assert_eq!(
        row,
        (
            Some("g-no-otp-2".to_owned()),
            Some("chi@example.com".to_owned()),
            None,
            true,
            true,
        )
    );
    let events: i64 = sqlx::query_scalar(
        r#"SELECT count(*) FROM "AuthEvent" WHERE "userId" = $1::text::uuid AND kind = 'LOGIN'"#,
    )
    .bind(done.body["id"].as_str().ok_or("id")?)
    .fetch_one(&world.pool)
    .await?;
    assert_eq!(events, 1);
    Ok(())
}

#[tokio::test]
async fn ac_4_signup_without_otp_keeps_cookie_validation_phone_taken_and_throttles() -> TestResult {
    let world = World::without_otp().await?;
    let existing = world.user("0901234567", None, true).await?;

    let missing_cookie = world
        .post(
            "/api/auth/google/complete",
            "",
            json!({ "name": "Chi", "phone": PHONE, "consent": true }),
        )
        .await?;
    assert_eq!(missing_cookie.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&missing_cookie), MSG_GOOGLE_SIGNUP_BROKEN);

    let pending = world
        .sign_in("g-no-otp-3")
        .await?
        .cookie("google_pending")?;

    for (body, expected) in [
        (json!({ "phone": PHONE, "consent": true }), MSG_NAME),
        (
            json!({ "name": "Chi", "phone": "123", "consent": true }),
            MSG_PHONE,
        ),
        (
            json!({ "name": "Chi", "phone": PHONE, "consent": false }),
            MSG_CONSENT,
        ),
    ] {
        let bad = world
            .post("/api/auth/google/complete", &pending, body.clone())
            .await?;
        assert_eq!(bad.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(message(&bad), expected, "{body}");
    }

    let taken = world
        .post(
            "/api/auth/google/complete",
            &pending,
            json!({ "name": "Chi", "phone": "0901234567", "consent": true }),
        )
        .await?;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    assert_eq!(message(&taken), MSG_PHONE_EXISTS_GOOGLE);
    assert_eq!(world.google_sub(existing).await?, None);

    for _ in 0..24 {
        let sent = world
            .post(
                "/api/auth/google/complete",
                &pending,
                json!({ "name": "Chi", "phone": "0901234567", "consent": true }),
            )
            .await?;
        assert_eq!(sent.status, StatusCode::CONFLICT);
    }
    let throttled = world
        .post(
            "/api/auth/google/complete",
            &pending,
            json!({ "name": "Chi", "phone": PHONE, "consent": true }),
        )
        .await?;
    assert_eq!(throttled.status, StatusCode::TOO_MANY_REQUESTS);
    Ok(())
}

#[tokio::test]
async fn ac_5_login_without_otp_logs_in_unverified_and_refuses_locked_or_deleted() -> TestResult {
    let world = World::without_otp().await?;
    let id = world.user(PHONE, Some("g-no-otp-4"), true).await?;
    let verified_before: Option<bool> = sqlx::query_scalar(
        r#"SELECT "phoneVerifiedAt" IS NOT NULL FROM "User" WHERE id = $1::text::uuid"#,
    )
    .bind(id.to_string())
    .fetch_one(&world.pool)
    .await?;
    assert_eq!(verified_before, Some(false));

    let sent = world.sign_in("g-no-otp-4").await?;
    assert_eq!(sent.status, StatusCode::FOUND);
    assert_eq!(sent.location, "/");
    let me = world.get("/api/auth/me", &sent.cookie("session")?).await?;
    assert_eq!(me.body["id"], id.to_string());
    let verified_after: Option<bool> = sqlx::query_scalar(
        r#"SELECT "phoneVerifiedAt" IS NOT NULL FROM "User" WHERE id = $1::text::uuid"#,
    )
    .bind(id.to_string())
    .fetch_one(&world.pool)
    .await?;
    assert_eq!(verified_after, Some(false));

    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(id.to_string())
        .execute(&world.pool)
        .await?;
    let locked = world.sign_in("g-no-otp-4").await?;
    assert_eq!(locked.location, "/?google_error=locked");
    assert!(locked.cookie("session").is_err());

    sqlx::query(
        r#"UPDATE "User" SET "lockedAt" = NULL, "deletedAt" = now() WHERE id = $1::text::uuid"#,
    )
    .bind(id.to_string())
    .execute(&world.pool)
    .await?;
    let deleted = world.sign_in("g-no-otp-4").await?;
    assert_eq!(deleted.location, "/?google_error=locked");
    assert!(deleted.cookie("session").is_err());
    Ok(())
}

#[tokio::test]
async fn ac_6_otp_and_verify_return_404_when_otp_provider_is_empty() -> TestResult {
    let world = World::without_otp().await?;
    let pending = world
        .sign_in("g-no-otp-5")
        .await?
        .cookie("google_pending")?;

    for (path, cookie, body) in [
        ("/api/auth/google/otp", "", None),
        (
            "/api/auth/google/otp",
            pending.as_str(),
            Some(signup(PHONE)),
        ),
        ("/api/auth/google/verify", "", None),
        (
            "/api/auth/google/verify",
            pending.as_str(),
            Some(json!({ "code": "123456" })),
        ),
    ] {
        let sent = world.send("POST", path, cookie, body).await?;
        assert_eq!(sent.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(message(&sent), "Not Found", "{path}");
        assert!(sent.cookies.is_empty(), "{path}");
    }
    Ok(())
}

#[tokio::test]
async fn ac_1_unknown_otp_provider_keeps_otp_required_and_fails_closed() -> TestResult {
    let world = World::with_otp(OtpConfig {
        provider: OtpProvider::Unknown,
        daily_cap: 200.0,
    })
    .await?;
    let pending = world
        .sign_in("g-unknown-otp")
        .await?
        .cookie("google_pending")?;

    let view = world.get("/api/auth/google/pending", &pending).await?;
    assert_eq!(view.status, StatusCode::OK);
    assert_eq!(view.body["otpRequired"], true);

    let without_code = world
        .post(
            "/api/auth/google/complete",
            &pending,
            json!({ "name": "Chi", "phone": PHONE, "consent": true }),
        )
        .await?;
    assert_eq!(without_code.status, StatusCode::BAD_REQUEST);

    let otp = world
        .post("/api/auth/google/otp", &pending, signup(PHONE))
        .await?;
    assert_eq!(otp.status, StatusCode::SERVICE_UNAVAILABLE);

    world
        .user(PHONE, Some("g-unknown-unverified"), true)
        .await?;
    let login = world.sign_in("g-unknown-unverified").await?;
    assert_eq!(login.status, StatusCode::FOUND);
    assert_eq!(login.location, "/?google=verify");
    assert!(login.cookie("google_verify").is_ok());
    assert!(login.cookie("session").is_err());
    Ok(())
}
