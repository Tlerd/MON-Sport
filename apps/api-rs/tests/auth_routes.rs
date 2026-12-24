use std::error::Error;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, AuthState, build_router};
use monsport_api::config::DEV_SESSION_SECRET;
use monsport_api::modules::auth::session::{issue_session, keyed_digest};
use monsport_api::modules::auth::{AuthUser, Passwords};
use monsport_api::modules::database::{Clock, health_pool, main_pool};
use monsport_api::shared::booking::Role;
use monsport_api::shared::booking_time::to_unix_ms;
use monsport_api::shared::messages::{
    LEGAL_DOCS_VERSION, MSG_ACCOUNT_LOCKED, MSG_BAD_CREDENTIALS, MSG_CONSENT, MSG_FORBIDDEN,
    MSG_INVALID, MSG_LOGIN_INVALID, MSG_PASSWORD_LENGTH, MSG_PHONE_TAKEN, MSG_TOO_MANY_ATTEMPTS,
    MSG_UNAUTHORIZED, MSG_WEAK_PASSWORD,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tokio::sync::Mutex as AsyncMutex;
use tokio::task::JoinSet;
use tower::ServiceExt;
use uuid::Uuid;

static DB_LOCK: AsyncMutex<()> = AsyncMutex::const_new(());

struct FixedClock(Mutex<OffsetDateTime>);

impl FixedClock {
    fn new(at: OffsetDateTime) -> Self {
        Self(Mutex::new(at))
    }

    fn set(&self, at: OffsetDateTime) {
        if let Ok(mut guard) = self.0.lock() {
            *guard = at;
        }
    }
}

impl Clock for FixedClock {
    fn now(&self) -> OffsetDateTime {
        match self.0.lock() {
            Ok(guard) => *guard,
            Err(_) => OffsetDateTime::UNIX_EPOCH,
        }
    }
}

fn db_url() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgresql://monsport:monsport@localhost:55432/monsport_test".to_owned()
    })
}

fn parse_dt(iso: &str) -> Result<OffsetDateTime, Box<dyn Error>> {
    Ok(OffsetDateTime::parse(iso, &Rfc3339)?)
}

fn dt_ms(dt: OffsetDateTime) -> Result<i64, Box<dyn Error>> {
    Ok(i64::try_from(to_unix_ms(dt))?)
}

fn cookie_for(user_id: Uuid, at: OffsetDateTime) -> Result<String, Box<dyn Error>> {
    let token = issue_session(DEV_SESSION_SECRET, &user_id.to_string(), dt_ms(at)?)
        .ok_or("issue_session failed")?;
    Ok(format!("session={token}"))
}

struct Fixtures {
    pool: PgPool,
    clock: Arc<FixedClock>,
    passwords: Passwords,
    app: Router,
    state: AppState,
}

async fn setup(now_iso: &str) -> Result<Fixtures, Box<dyn Error>> {
    let url = db_url();
    let pool = main_pool(&url, 2)?;
    let health = health_pool(&url, 1)?;
    let clock = Arc::new(FixedClock::new(parse_dt(now_iso)?));
    let auth = AuthState::default();
    let passwords = auth.passwords.clone();
    passwords.reset_calls();
    let state = AppState {
        db: pool.clone(),
        health_pool: health,
        clock: clock.clone(),
        auth,
        lobby: Default::default(),
        vapid: None,
        oauth: Default::default(),
        otp: Default::default(),
        google: Default::default(),
    };
    let app = build_router(state.clone());

    sqlx::query(r#"TRUNCATE "Booking", "Court", "Venue", "User", "AuthThrottle" CASCADE"#)
        .execute(&pool)
        .await?;

    Ok(Fixtures {
        pool,
        clock,
        passwords,
        app,
        state,
    })
}

async fn insert_user(
    pool: &PgPool,
    name: &str,
    phone: &str,
    role: &str,
    password_hash: Option<&str>,
    consent_at: Option<OffsetDateTime>,
    consent_version: Option<&str>,
) -> Result<Uuid, Box<dyn Error>> {
    let id = Uuid::now_v7();
    let consent_ms = consent_at.map(dt_ms).transpose()?;
    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, "consentAt", "consentVersion")
           VALUES ($1::text::uuid, $2, $3, $4, $5::"Role", to_timestamp($6::bigint::double precision / 1000)::timestamptz(3), $7)"#,
    )
    .bind(id.to_string())
    .bind(name)
    .bind(phone)
    .bind(password_hash)
    .bind(role)
    .bind(consent_ms)
    .bind(consent_version)
    .execute(pool)
    .await?;
    Ok(id)
}

async fn send(
    app: &Router,
    req: Request<Body>,
) -> Result<(StatusCode, axum::http::HeaderMap, Value), Box<dyn Error>> {
    let res = app.clone().oneshot(req).await?;
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await?.to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, headers, json))
}

async fn post_json(
    app: &Router,
    path: &str,
    body: &Value,
    ip: Option<&str>,
    cookie: Option<&str>,
) -> Result<(StatusCode, axum::http::HeaderMap, Value), Box<dyn Error>> {
    let mut builder = Request::post(path).header(header::CONTENT_TYPE, "application/json");
    if let Some(ip) = ip {
        builder = builder.header("x-forwarded-for", ip);
    }
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    let req = builder.body(Body::from(serde_json::to_vec(body)?))?;
    send(app, req).await
}

async fn post_json_status(
    app: Router,
    path: &'static str,
    body: Value,
    ip: String,
) -> Result<StatusCode, String> {
    let bytes = serde_json::to_vec(&body).map_err(|e| e.to_string())?;
    let req = Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", ip)
        .body(Body::from(bytes))
        .map_err(|e| e.to_string())?;
    let res = match app.oneshot(req).await {
        Ok(res) => res,
        Err(never) => match never {},
    };
    Ok(res.status())
}

async fn get_me(app: &Router, cookie: Option<&str>) -> Result<(StatusCode, Value), Box<dyn Error>> {
    let mut builder = Request::get("/api/auth/me");
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    let (status, _, body) = send(app, builder.body(Body::empty())?).await?;
    Ok((status, body))
}

#[tokio::test]
async fn ac_1_register_creates_user_sets_session_and_logs_in() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;

    let lan = json!({
        "name": "Lan",
        "phone": "0901112233",
        "password": "san-cau-long-2026",
        "consent": true,
        "role": "ADMIN"
    });
    let (status, headers, body) = post_json(&f.app, "/api/auth/register", &lan, None, None).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["name"], "Lan");
    assert_eq!(body["role"], "USER");
    assert_eq!(body["consentRequired"], false);
    assert!(body["id"].as_str().is_some());

    let set_cookie = headers
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .ok_or("missing set-cookie")?;
    assert!(set_cookie.starts_with("session="));
    assert!(set_cookie.contains("HttpOnly"));
    let cookie_pair = set_cookie.split(';').next().ok_or("cookie split")?;
    let (me_status, me_body) = get_me(&f.app, Some(cookie_pair)).await?;
    assert_eq!(me_status, StatusCode::OK);
    assert_eq!(me_body["name"], "Lan");

    let stored_ver: Option<String> =
        sqlx::query_scalar(r#"SELECT "consentVersion" FROM "User" WHERE phone = '0901112233'"#)
            .fetch_one(&f.pool)
            .await?;
    assert_eq!(stored_ver.as_deref(), Some(LEGAL_DOCS_VERSION));

    let (login_status, _, login_body) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901112233", "password": "san-cau-long-2026" }),
        None,
        None,
    )
    .await?;
    assert_eq!(login_status, StatusCode::OK);
    assert_eq!(login_body["role"], "USER");
    Ok(())
}

#[tokio::test]
async fn ac_2_register_rejects_duplicate_phone() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let an_hash = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(
        &f.pool,
        "An",
        "0901234567",
        "USER",
        Some(&an_hash),
        None,
        None,
    )
    .await?;

    let dup = json!({
        "name": "An2",
        "phone": "0901234567",
        "password": "san-cau-long-2026",
        "consent": true
    });
    let (dup_status, _, dup_body) =
        post_json(&f.app, "/api/auth/register", &dup, None, None).await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);
    assert_eq!(
        dup_body,
        json!({ "message": MSG_PHONE_TAKEN, "error": "Conflict", "statusCode": 409 })
    );
    Ok(())
}

#[tokio::test]
async fn ac_3_register_parallel_duplicate_phone_allows_only_one() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let parallel_body = json!({
        "name": "Lan2",
        "phone": "0901112244",
        "password": "san-cau-long-2026",
        "consent": true
    });
    let mut set = JoinSet::new();
    for i in 0..10 {
        let app = f.app.clone();
        let body = parallel_body.clone();
        set.spawn(post_json_status(
            app,
            "/api/auth/register",
            body,
            format!("203.0.113.{}", i + 10),
        ));
    }
    let mut codes = Vec::with_capacity(10);
    while let Some(res) = set.join_next().await {
        codes.push(res??);
    }
    assert_eq!(
        codes.iter().filter(|&&c| c == StatusCode::CREATED).count(),
        1
    );
    assert_eq!(
        codes.iter().filter(|&&c| c == StatusCode::CONFLICT).count(),
        9
    );
    Ok(())
}

#[tokio::test]
async fn ac_4_register_validates_fields_skill_and_body_limits() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;

    let (no_consent_status, _, no_consent_body) = post_json(
        &f.app,
        "/api/auth/register",
        &json!({ "name": "Lan3", "phone": "0901112255", "password": "san-cau-long-2026", "consent": false }),
        None,
        None,
    )
    .await?;
    assert_eq!(no_consent_status, StatusCode::BAD_REQUEST);
    assert_eq!(no_consent_body["message"], MSG_CONSENT);

    let (short_pw_status, _, short_pw_body) = post_json(
        &f.app,
        "/api/auth/register",
        &json!({ "name": "Lan3", "phone": "0901112255", "password": "1234567", "consent": true }),
        None,
        None,
    )
    .await?;
    assert_eq!(short_pw_status, StatusCode::BAD_REQUEST);
    assert_eq!(short_pw_body["message"], MSG_PASSWORD_LENGTH);

    let (weak_pw_status, _, weak_pw_body) = post_json(
        &f.app,
        "/api/auth/register",
        &json!({ "name": "Lan3", "phone": "0901112255", "password": "matkhau123", "consent": true }),
        None,
        None,
    )
    .await?;
    assert_eq!(weak_pw_status, StatusCode::BAD_REQUEST);
    assert_eq!(weak_pw_body["message"], MSG_WEAK_PASSWORD);

    let (skill_status, _, _) = post_json(
        &f.app,
        "/api/auth/register",
        &json!({
            "name": "Lan4",
            "phone": "0901112266",
            "password": "san-cau-long-2026",
            "skillLevel": "INTERMEDIATE",
            "consent": true
        }),
        None,
        None,
    )
    .await?;
    assert_eq!(skill_status, StatusCode::CREATED);
    let stored_skill: Option<String> =
        sqlx::query_scalar(r#"SELECT "skillLevel"::text FROM "User" WHERE phone = '0901112266'"#)
            .fetch_one(&f.pool)
            .await?;
    assert_eq!(stored_skill.as_deref(), Some("INTERMEDIATE"));

    let bad_json_req = Request::post("/api/auth/register")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{bad json"))?;
    let (bad_json_status, _, _) = send(&f.app, bad_json_req).await?;
    assert_eq!(bad_json_status, StatusCode::BAD_REQUEST);

    let huge = format!("{{\"name\":\"{}\"}}", "a".repeat(102_500));
    let too_large_req = Request::post("/api/auth/register")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(huge))?;
    let (too_large_status, _, _) = send(&f.app, too_large_req).await?;
    assert_eq!(too_large_status, StatusCode::PAYLOAD_TOO_LARGE);

    let form_req = Request::post("/api/auth/register")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("name=Lan&phone=0901112277"))?;
    let (form_status, _, form_body) = send(&f.app, form_req).await?;
    assert_eq!(form_status, StatusCode::BAD_REQUEST);
    assert_eq!(form_body["message"], MSG_INVALID);
    Ok(())
}

#[tokio::test]
async fn guard_and_consent_enforce_revocation_roles_and_versions() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let sign_up_at = parse_dt("2026-12-03T09:00:00+07:00")?;
    let later = parse_dt("2026-12-03T10:30:00+07:00")?;
    let f = setup("2026-12-03T09:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("san-cau-long-2026")
        .await
        .map_err(|e| format!("{e:?}"))?;

    let admin_id = insert_user(
        &f.pool,
        "admin",
        "0900000000",
        "ADMIN",
        Some(&pw),
        None,
        None,
    )
    .await?;
    let owner_id = insert_user(
        &f.pool,
        "Bình",
        "0912345678",
        "OWNER",
        Some(&pw),
        None,
        None,
    )
    .await?;
    let an_id = insert_user(
        &f.pool,
        "An",
        "0901234567",
        "USER",
        Some(&pw),
        Some(sign_up_at),
        Some("2026-10-17"),
    )
    .await?;
    let chi_id = insert_user(
        &f.pool,
        "Chi",
        "0901234568",
        "USER",
        Some(&pw),
        Some(sign_up_at),
        Some(LEGAL_DOCS_VERSION),
    )
    .await?;
    let staff_id = insert_user(&f.pool, "Hà", "0901234569", "STAFF", Some(&pw), None, None).await?;

    let venue_id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'A', 'A', '0912345678', 360, 1380)"#,
    )
    .bind(venue_id.to_string())
    .bind(owner_id.to_string())
    .execute(&f.pool)
    .await?;
    sqlx::query(r#"UPDATE "User" SET "staffVenueId" = $1::text::uuid WHERE id = $2::text::uuid"#)
        .bind(venue_id.to_string())
        .bind(staff_id.to_string())
        .execute(&f.pool)
        .await?;

    let staff_cookie = cookie_for(staff_id, sign_up_at)?;
    let mut parts = Request::get("/api/auth/me")
        .header(header::COOKIE, &staff_cookie)
        .body(Body::empty())?
        .into_parts()
        .0;
    let extracted = AuthUser::from_request_parts(&mut parts, &f.state)
        .await
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(extracted.id, staff_id);
    assert_eq!(extracted.role, Role::Staff);
    assert!(extracted.consent_required);
    assert_eq!(extracted.staff_venue_id, Some(venue_id));

    for (id, expected_required) in [
        (an_id, true),
        (owner_id, true),
        (staff_id, true),
        (chi_id, false),
        (admin_id, false),
    ] {
        let (st, body) = get_me(&f.app, Some(&cookie_for(id, sign_up_at)?)).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["consentRequired"], expected_required);
    }

    let (no_sess_st, _, no_sess_body) = post_json(
        &f.app,
        "/api/auth/consent",
        &json!({ "consent": true }),
        None,
        None,
    )
    .await?;
    assert_eq!(no_sess_st, StatusCode::UNAUTHORIZED);
    assert_eq!(no_sess_body["message"], MSG_UNAUTHORIZED);

    let (adm_st, _, adm_body) = post_json(
        &f.app,
        "/api/auth/consent",
        &json!({ "consent": true }),
        None,
        Some(&cookie_for(admin_id, sign_up_at)?),
    )
    .await?;
    assert_eq!(adm_st, StatusCode::FORBIDDEN);
    assert_eq!(adm_body["message"], MSG_FORBIDDEN);

    f.clock.set(later);
    let an_cookie = cookie_for(an_id, sign_up_at)?;
    let (bad_c_st, _, bad_c_body) = post_json(
        &f.app,
        "/api/auth/consent",
        &json!({ "consent": false }),
        None,
        Some(&an_cookie),
    )
    .await?;
    assert_eq!(bad_c_st, StatusCode::BAD_REQUEST);
    assert_eq!(bad_c_body["message"], MSG_CONSENT);

    let (c_st, _, c_body) = post_json(
        &f.app,
        "/api/auth/consent",
        &json!({ "consent": true }),
        None,
        Some(&an_cookie),
    )
    .await?;
    assert_eq!(c_st, StatusCode::OK);
    assert_eq!(c_body["consentRequired"], false);

    f.clock.set(parse_dt("2026-12-03T11:00:00+07:00")?);
    let (c2_st, _, _) = post_json(
        &f.app,
        "/api/auth/consent",
        &json!({ "consent": true }),
        None,
        Some(&an_cookie),
    )
    .await?;
    assert_eq!(c2_st, StatusCode::OK);
    let consent_at_ms: i64 = sqlx::query_scalar(
        r#"SELECT (EXTRACT(EPOCH FROM "consentAt") * 1000)::bigint FROM "User" WHERE id = $1::text::uuid"#,
    )
    .bind(an_id.to_string())
    .fetch_one(&f.pool)
    .await?;
    assert_eq!(consent_at_ms, dt_ms(later)?);

    let valid_from = parse_dt("2026-12-03T10:00:00+07:00")?;
    sqlx::query(
        r#"UPDATE "User" SET "sessionsValidFrom" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3) WHERE id = $1::text::uuid"#,
    )
    .bind(an_id.to_string())
    .bind(dt_ms(valid_from)?)
    .execute(&f.pool)
    .await?;
    assert_eq!(
        get_me(&f.app, Some(&cookie_for(an_id, valid_from)?))
            .await?
            .0,
        StatusCode::OK
    );
    let one_ms_before = valid_from - time::Duration::milliseconds(1);
    assert_eq!(
        get_me(&f.app, Some(&cookie_for(an_id, one_ms_before)?))
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );

    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(an_id.to_string())
        .execute(&f.pool)
        .await?;
    assert_eq!(
        get_me(&f.app, Some(&cookie_for(an_id, valid_from)?))
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );

    sqlx::query(
        r#"UPDATE "User" SET "lockedAt" = NULL, "deletedAt" = now() WHERE id = $1::text::uuid"#,
    )
    .bind(an_id.to_string())
    .execute(&f.pool)
    .await?;
    assert_eq!(
        get_me(&f.app, Some(&cookie_for(an_id, valid_from)?))
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );
    Ok(())
}

#[tokio::test]
async fn login_timing_locked_deleted_and_logout_match_nestjs() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    let locked_id = insert_user(
        &f.pool,
        "Locked",
        "0901111111",
        "USER",
        Some(&pw),
        None,
        None,
    )
    .await?;
    insert_user(&f.pool, "Google", "0902222222", "USER", None, None, None).await?;
    let deleted_id = insert_user(
        &f.pool,
        "Deleted",
        "0903333333",
        "USER",
        Some(&pw),
        None,
        None,
    )
    .await?;

    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(locked_id.to_string())
        .execute(&f.pool)
        .await?;
    sqlx::query(r#"UPDATE "User" SET "deletedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(deleted_id.to_string())
        .execute(&f.pool)
        .await?;

    f.passwords.reset_calls();
    let (unknown_st, _, unknown_body) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0909999999", "password": "test-password" }),
        None,
        None,
    )
    .await?;
    assert_eq!(unknown_st, StatusCode::UNAUTHORIZED);
    assert_eq!(unknown_body["message"], MSG_BAD_CREDENTIALS);
    assert_eq!(f.passwords.verify_calls(), 1);

    let (google_st, _, google_body) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0902222222", "password": "test-password" }),
        None,
        None,
    )
    .await?;
    assert_eq!(google_st, StatusCode::UNAUTHORIZED);
    assert_eq!(google_body["message"], MSG_BAD_CREDENTIALS);
    assert_eq!(f.passwords.verify_calls(), 2);

    let (del_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0903333333", "password": "test-password" }),
        None,
        None,
    )
    .await?;
    assert_eq!(del_st, StatusCode::UNAUTHORIZED);

    let (bad_login_st, _, bad_login_body) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "bad", "password": "" }),
        None,
        None,
    )
    .await?;
    assert_eq!(bad_login_st, StatusCode::BAD_REQUEST);
    assert_eq!(bad_login_body["message"], MSG_LOGIN_INVALID);

    let (wrong_locked_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901111111", "password": "wrong" }),
        Some("203.0.113.5"),
        None,
    )
    .await?;
    assert_eq!(wrong_locked_st, StatusCode::UNAUTHORIZED);

    let (locked_st, _, locked_body) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901111111", "password": "test-password" }),
        Some("203.0.113.5"),
        None,
    )
    .await?;
    assert_eq!(locked_st, StatusCode::FORBIDDEN);
    assert_eq!(locked_body["message"], MSG_ACCOUNT_LOCKED);

    let phone_digest = keyed_digest(DEV_SESSION_SECRET, "0901111111").ok_or("digest")?;
    let remaining: i64 =
        sqlx::query_scalar(r#"SELECT count(*) FROM "AuthThrottle" WHERE key = $1"#)
            .bind(format!("login-phone:{phone_digest}"))
            .fetch_one(&f.pool)
            .await?;
    assert_eq!(remaining, 1);

    let (out_st, out_headers, _) = send(
        &f.app,
        Request::post("/api/auth/logout").body(Body::empty())?,
    )
    .await?;
    assert_eq!(out_st, StatusCode::NO_CONTENT);
    assert_eq!(
        out_headers
            .get(header::SET_COOKIE)
            .and_then(|v| v.to_str().ok()),
        Some("session=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT")
    );
    Ok(())
}

#[tokio::test]
async fn ac_1_login_throttle_blocks_11th_without_argon2_verify_spy() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(&f.pool, "An", "0901234567", "USER", Some(&pw), None, None).await?;
    f.passwords.reset_calls();

    for i in 1..=10 {
        let (st, _, _) = post_json(
            &f.app,
            "/api/auth/login",
            &json!({ "phone": "0901234567", "password": "wrong" }),
            Some(&format!("203.0.113.{i}")),
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }

    let (st, headers, body) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "test-password" }),
        Some("203.0.113.11"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        body,
        json!({ "statusCode": 429, "message": MSG_TOO_MANY_ATTEMPTS })
    );
    assert_eq!(
        headers
            .get(header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok()),
        Some("900")
    );
    assert_eq!(headers.get(header::SET_COOKIE), None);
    assert_eq!(f.passwords.verify_calls(), 10);
    Ok(())
}

#[tokio::test]
async fn ac_2_login_succeeds_after_15_minute_window_ends() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(&f.pool, "An", "0901234567", "USER", Some(&pw), None, None).await?;

    for i in 1..=10 {
        let (st, _, _) = post_json(
            &f.app,
            "/api/auth/login",
            &json!({ "phone": "0901234567", "password": "wrong" }),
            Some(&format!("203.0.113.{i}")),
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }
    let (blocked_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "test-password" }),
        Some("203.0.113.11"),
        None,
    )
    .await?;
    assert_eq!(blocked_st, StatusCode::TOO_MANY_REQUESTS);

    f.clock.set(parse_dt("2026-10-17T10:15:00+07:00")?);
    let (ok_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "test-password" }),
        Some("203.0.113.12"),
        None,
    )
    .await?;
    assert_eq!(ok_st, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn ac_5_parallel_wrong_logins_return_ten_401_and_ten_429() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(&f.pool, "An", "0901234567", "USER", Some(&pw), None, None).await?;

    let mut set = JoinSet::new();
    for i in 1..=20 {
        let app = f.app.clone();
        set.spawn(post_json_status(
            app,
            "/api/auth/login",
            json!({ "phone": "0901234567", "password": "wrong" }),
            format!("203.0.113.{i}"),
        ));
    }
    let mut codes = Vec::with_capacity(20);
    while let Some(res) = set.join_next().await {
        codes.push(res??);
    }
    assert_eq!(
        codes
            .iter()
            .filter(|&&c| c == StatusCode::UNAUTHORIZED)
            .count(),
        10
    );
    assert_eq!(
        codes
            .iter()
            .filter(|&&c| c == StatusCode::TOO_MANY_REQUESTS)
            .count(),
        10
    );
    Ok(())
}

#[tokio::test]
async fn ac_9_throttle_rows_store_hashed_phone_and_ip() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(&f.pool, "An", "0901234567", "USER", Some(&pw), None, None).await?;

    let (st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "wrong" }),
        Some("203.0.113.1"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    let phone_digest = keyed_digest(DEV_SESSION_SECRET, "0901234567").ok_or("digest")?;
    let keys: Vec<String> = sqlx::query_scalar(r#"SELECT key FROM "AuthThrottle""#)
        .fetch_all(&f.pool)
        .await?;
    assert!(keys.contains(&format!("login-phone:{phone_digest}")));
    assert!(
        !keys
            .iter()
            .any(|k| k.contains("0901234567") || k.contains("203.0.113.1"))
    );
    Ok(())
}

#[tokio::test]
async fn ac_6_register_throttle_blocks_21st_without_argon2_hash_spy() -> Result<(), Box<dyn Error>>
{
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    f.passwords.reset_calls();

    for i in 0..20 {
        let phone = format!("0{}", 902_000_000 + i);
        let (st, _, _) = post_json(
            &f.app,
            "/api/auth/register",
            &json!({
                "name": "Lan",
                "phone": phone,
                "password": "san-cau-long-2026",
                "consent": true
            }),
            Some("203.0.113.9"),
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::CREATED);
    }

    let (st, headers, body) = post_json(
        &f.app,
        "/api/auth/register",
        &json!({
            "name": "Lan",
            "phone": "0902000020",
            "password": "san-cau-long-2026",
            "consent": true
        }),
        Some("203.0.113.9"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        body,
        json!({ "statusCode": 429, "message": MSG_TOO_MANY_ATTEMPTS })
    );
    assert_eq!(
        headers
            .get(header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok()),
        Some("3600")
    );
    assert_eq!(f.passwords.hash_calls(), 20);

    let (other_st, _, _) = post_json(
        &f.app,
        "/api/auth/register",
        &json!({
            "name": "Lan",
            "phone": "0902000020",
            "password": "san-cau-long-2026",
            "consent": true
        }),
        Some("203.0.113.10"),
        None,
    )
    .await?;
    assert_eq!(other_st, StatusCode::CREATED);
    Ok(())
}

#[tokio::test]
async fn ac_4_ip_throttle_blocks_31st_via_connect_info() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(&f.pool, "An", "0901234567", "USER", Some(&pw), None, None).await?;

    for i in 0..30 {
        let phone = format!("0{}", 911_000_000 + i);
        let mut req = Request::post("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&json!({
                "phone": phone,
                "password": "wrong"
            }))?))?;
        req.extensions_mut()
            .insert(ConnectInfo(SocketAddr::from(([203, 0, 113, 7], 4000))));
        let (st, _, _) = send(&f.app, req).await?;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }

    let mut blocked_req = Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&json!({
            "phone": "0901234567",
            "password": "test-password"
        }))?))?;
    blocked_req
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([203, 0, 113, 7], 4000))));
    let (blocked_st, _, _) = send(&f.app, blocked_req).await?;
    assert_eq!(blocked_st, StatusCode::TOO_MANY_REQUESTS);

    let (other_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "test-password" }),
        Some("203.0.113.8"),
        None,
    )
    .await?;
    assert_eq!(other_st, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn ac_7_forged_xff_shares_ip_throttle_counter() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(&f.pool, "An", "0901234567", "USER", Some(&pw), None, None).await?;

    for i in 0..30 {
        let phone = format!("0{}", 911_000_000 + i);
        let (st, _, _) = post_json(
            &f.app,
            "/api/auth/login",
            &json!({ "phone": phone, "password": "wrong" }),
            Some("203.0.113.7"),
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }

    let (xff_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "wrong" }),
        Some("198.51.100.1, 203.0.113.7"),
        None,
    )
    .await?;
    assert_eq!(xff_st, StatusCode::TOO_MANY_REQUESTS);
    Ok(())
}

#[tokio::test]
async fn ac_8_ipv6_same_64_shares_ip_throttle_counter() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(&f.pool, "An", "0901234567", "USER", Some(&pw), None, None).await?;

    for i in 0..30 {
        let phone = format!("0{}", 912_000_000 + i);
        let (st, _, _) = post_json(
            &f.app,
            "/api/auth/login",
            &json!({ "phone": phone, "password": "wrong" }),
            Some("2001:db8:1:2::a"),
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }
    let (v6_same_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "test-password" }),
        Some("2001:db8:1:2::b"),
        None,
    )
    .await?;
    assert_eq!(v6_same_st, StatusCode::TOO_MANY_REQUESTS);

    let (v6_other_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "test-password" }),
        Some("2001:db8:1:3::a"),
        None,
    )
    .await?;
    assert_eq!(v6_other_st, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn ac_17_blocked_ip_does_not_count_on_phone_and_cleans_old() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    insert_user(&f.pool, "An", "0901234567", "USER", Some(&pw), None, None).await?;

    for i in 0..30 {
        let phone = format!("0{}", 911_000_000 + i);
        let (st, _, _) = post_json(
            &f.app,
            "/api/auth/login",
            &json!({ "phone": phone, "password": "wrong" }),
            Some("203.0.113.7"),
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }

    let (blocked_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "wrong" }),
        Some("203.0.113.7"),
        None,
    )
    .await?;
    assert_eq!(blocked_st, StatusCode::TOO_MANY_REQUESTS);

    let an_digest = keyed_digest(DEV_SESSION_SECRET, "0901234567").ok_or("digest")?;
    let phone_rows: i64 =
        sqlx::query_scalar(r#"SELECT count(*) FROM "AuthThrottle" WHERE key = $1"#)
            .bind(format!("login-phone:{an_digest}"))
            .fetch_one(&f.pool)
            .await?;
    assert_eq!(phone_rows, 0);

    let next_day = parse_dt("2026-10-17T10:00:00+07:00")? + time::Duration::hours(25);
    f.clock.set(next_day);
    let (after_cleanup_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901234567", "password": "wrong" }),
        Some("203.0.113.8"),
        None,
    )
    .await?;
    assert_eq!(after_cleanup_st, StatusCode::UNAUTHORIZED);
    let window_starts: Vec<i64> = sqlx::query_scalar(
        r#"SELECT (EXTRACT(EPOCH FROM "windowStart") * 1000)::bigint FROM "AuthThrottle""#,
    )
    .fetch_all(&f.pool)
    .await?;
    assert!(!window_starts.is_empty());
    let next_day_ms = dt_ms(next_day)?;
    assert!(window_starts.into_iter().all(|ms| ms == next_day_ms));
    Ok(())
}

#[tokio::test]
async fn ac_locked_login_returns_403_without_clearing_throttle() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup("2026-10-17T10:00:00+07:00").await?;
    let pw = f
        .passwords
        .hash("test-password")
        .await
        .map_err(|e| format!("{e:?}"))?;
    let locked_id = insert_user(
        &f.pool,
        "Locked",
        "0901111111",
        "USER",
        Some(&pw),
        None,
        None,
    )
    .await?;
    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(locked_id.to_string())
        .execute(&f.pool)
        .await?;

    for i in 1..=9 {
        let (st, _, _) = post_json(
            &f.app,
            "/api/auth/login",
            &json!({ "phone": "0901111111", "password": "wrong" }),
            Some(&format!("203.0.113.{i}")),
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }

    let (locked_st, _, locked_body) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901111111", "password": "test-password" }),
        Some("203.0.113.10"),
        None,
    )
    .await?;
    assert_eq!(locked_st, StatusCode::FORBIDDEN);
    assert_eq!(locked_body["message"], MSG_ACCOUNT_LOCKED);

    let phone_digest = keyed_digest(DEV_SESSION_SECRET, "0901111111").ok_or("digest")?;
    let count: i32 = sqlx::query_scalar(r#"SELECT count FROM "AuthThrottle" WHERE key = $1"#)
        .bind(format!("login-phone:{phone_digest}"))
        .fetch_one(&f.pool)
        .await?;
    assert_eq!(count, 10);

    let (throttled_st, _, _) = post_json(
        &f.app,
        "/api/auth/login",
        &json!({ "phone": "0901111111", "password": "test-password" }),
        Some("203.0.113.11"),
        None,
    )
    .await?;
    assert_eq!(throttled_st, StatusCode::TOO_MANY_REQUESTS);
    Ok(())
}
