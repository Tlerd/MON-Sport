#![allow(dead_code)]

use std::error::Error;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router};
use monsport_api::config::DEV_SESSION_SECRET;
use monsport_api::modules::auth::Passwords;
use monsport_api::modules::auth::session::issue_session;
use monsport_api::modules::database::{Clock, health_pool, main_pool};
use monsport_api::shared::booking_time::to_unix_ms;
use serde_json::Value;
use sqlx::PgPool;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tokio::sync::Mutex as AsyncMutex;
use tower::ServiceExt;
use uuid::Uuid;

pub type TestResult<T = ()> = Result<T, Box<dyn Error + Send + Sync>>;

pub const MISSING: &str = "0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";
pub const PASSWORD: &str = "test-password";

pub static DB_LOCK: AsyncMutex<()> = AsyncMutex::const_new(());

pub struct FixedClock(Mutex<OffsetDateTime>);

impl FixedClock {
    pub fn new(at: OffsetDateTime) -> Self {
        Self(Mutex::new(at))
    }

    pub fn set(&self, at: OffsetDateTime) {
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

pub struct Reply {
    pub status: StatusCode,
    pub body: Value,
    pub set_cookie: Option<String>,
    pub cache_control: Option<String>,
}

pub fn db_url() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgresql://monsport:monsport@localhost:55432/monsport_test".to_owned()
    })
}

pub fn at(text: &str) -> TestResult<OffsetDateTime> {
    Ok(OffsetDateTime::parse(text, &Rfc3339)?)
}

pub fn ms_of(time: OffsetDateTime) -> TestResult<i64> {
    Ok(i64::try_from(to_unix_ms(time))?)
}

pub fn session_cookie(id: Uuid, issued: OffsetDateTime) -> TestResult<String> {
    let token = issue_session(DEV_SESSION_SECRET, &id.to_string(), ms_of(issued)?)
        .ok_or("issue_session failed")?;
    Ok(format!("session={token}"))
}

pub async fn send_on(
    app: Router,
    method: &str,
    path: &str,
    cookie: Option<String>,
    body: Option<Value>,
) -> TestResult<Reply> {
    let mut builder = Request::builder().method(method).uri(path);
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    let request = match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&body)?))?,
        None => builder.body(Body::empty())?,
    };
    let response = app.oneshot(request).await?;
    let status = response.status();
    let set_cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.split(';').next().unwrap_or_default().to_owned());
    let cache_control = response
        .headers()
        .get(header::CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = response.into_body().collect().await?.to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok(Reply {
        status,
        body,
        set_cookie,
        cache_control,
    })
}

pub async fn send_owned(
    app: Router,
    method: &'static str,
    path: String,
    cookie: Option<String>,
    body: Option<Value>,
) -> TestResult<Reply> {
    send_on(app, method, &path, cookie, body).await
}

pub struct Harness {
    pub pool: PgPool,
    pub clock: Arc<FixedClock>,
    pub app: Router,
    pub password_hash: String,
}

impl Harness {
    pub async fn new(now: OffsetDateTime) -> TestResult<Self> {
        let url = db_url();
        let pool = main_pool(&url, 8)?;
        let health = health_pool(&url, 1)?;
        let clock = Arc::new(FixedClock::new(now));
        let app = build_router(AppState::new(pool.clone(), health, clock.clone()));
        sqlx::query(
            r#"TRUNCATE "AccessToken", "Notification", "MatchPlayer", "Match", "Booking", "Court", "Venue", "User", "AuthThrottle" CASCADE"#,
        )
        .execute(&pool)
        .await?;
        let password_hash = Passwords::new()
            .hash(PASSWORD)
            .await
            .map_err(|_| "password hash failed")?;
        Ok(Self {
            pool,
            clock,
            app,
            password_hash,
        })
    }

    pub async fn call(
        &self,
        method: &str,
        path: &str,
        who: Option<Uuid>,
        body: Option<Value>,
    ) -> TestResult<Reply> {
        let cookie = match who {
            Some(id) => Some(session_cookie(id, self.clock.now())?),
            None => None,
        };
        send_on(self.app.clone(), method, path, cookie, body).await
    }

    pub async fn call_with_cookie(
        &self,
        method: &str,
        path: &str,
        cookie: &str,
        body: Option<Value>,
    ) -> TestResult<Reply> {
        send_on(
            self.app.clone(),
            method,
            path,
            Some(cookie.to_owned()),
            body,
        )
        .await
    }

    pub async fn user(
        &self,
        name: &str,
        phone: &str,
        role: &str,
        staff_venue: Option<Uuid>,
    ) -> TestResult<Uuid> {
        let id = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, "staffVenueId")
               VALUES ($1::text::uuid, $2, $3, $4, $5::"Role", $6::text::uuid)"#,
        )
        .bind(id.to_string())
        .bind(name)
        .bind(phone)
        .bind(&self.password_hash)
        .bind(role)
        .bind(staff_venue.map(|venue| venue.to_string()))
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    pub async fn venue(
        &self,
        owner: Uuid,
        name: &str,
        phone: &str,
        opens: i32,
        closes: i32,
    ) -> TestResult<Uuid> {
        let id = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt")
               VALUES ($1::text::uuid, $2::text::uuid, $3, 'Địa chỉ', $4, $5, $6)"#,
        )
        .bind(id.to_string())
        .bind(owner.to_string())
        .bind(name)
        .bind(phone)
        .bind(opens)
        .bind(closes)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    pub async fn court(&self, venue: Uuid, name: &str, normal: i32, peak: i32) -> TestResult<Uuid> {
        let id = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak")
               VALUES ($1::text::uuid, $2::text::uuid, $3, 'BADMINTON'::"Sport", $4, $5)"#,
        )
        .bind(id.to_string())
        .bind(venue.to_string())
        .bind(name)
        .bind(normal)
        .bind(peak)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    pub async fn count(&self, sql: &str) -> TestResult<i64> {
        Ok(sqlx::query_scalar(sql).fetch_one(&self.pool).await?)
    }

    pub async fn user_ms(&self, id: Uuid, column: &str) -> TestResult<Option<i64>> {
        let sql = format!(
            r#"SELECT (EXTRACT(EPOCH FROM "{column}") * 1000)::bigint FROM "User" WHERE id = $1::text::uuid"#
        );
        Ok(sqlx::query_scalar(&sql)
            .bind(id.to_string())
            .fetch_one(&self.pool)
            .await?)
    }
}

pub fn message(reply: &Reply) -> &str {
    reply.body["message"].as_str().unwrap_or_default()
}

pub async fn wait_blocked_by(pool: &PgPool, pid: i32) -> TestResult<bool> {
    for _ in 0..200 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity WHERE $1::int = ANY (pg_blocking_pids(pid))",
        )
        .bind(pid)
        .fetch_one(pool)
        .await?;
        if waiting > 0 {
            return Ok(true);
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    Ok(false)
}
