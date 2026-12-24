use sqlx::{FromRow, PgExecutor, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AppError;
use crate::shared::convert::instant_ms;

use super::extract::ClientMeta;
use super::guard::is_session_revoked;

#[derive(FromRow)]
struct LogoutUserRow {
    locked: bool,
    deleted: bool,
    #[sqlx(rename = "sessionsValidFromMs")]
    sessions_valid_from_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, sqlx::Type)]
#[sqlx(type_name = "AuthEventKind", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuthEventKind {
    Login,
    Logout,
}

impl AuthEventKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Login => "LOGIN",
            Self::Logout => "LOGOUT",
        }
    }
}

async fn insert_auth_event<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    kind: AuthEventKind,
    at: OffsetDateTime,
    meta: &ClientMeta,
    session_issued_at_ms: Option<i64>,
) -> Result<(), AppError> {
    let id = Uuid::now_v7();
    let at_ms = instant_ms(at)?;
    sqlx::query(
        r#"INSERT INTO "AuthEvent" (id, "userId", kind, at, ip, "sourcePort", "sessionIssuedAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::"AuthEventKind",
                   to_timestamp($4::bigint::double precision / 1000)::timestamptz(3), $5, $6,
                   to_timestamp($7::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(id.to_string())
    .bind(user_id.to_string())
    .bind(kind.as_str())
    .bind(at_ms)
    .bind(&meta.ip)
    .bind(meta.source_port)
    .bind(session_issued_at_ms)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn record_auth_event<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    kind: AuthEventKind,
    at: OffsetDateTime,
    meta: &ClientMeta,
) -> Result<(), AppError> {
    insert_auth_event(executor, user_id, kind, at, meta, None).await
}

pub async fn record_logout_if_valid(
    pool: &PgPool,
    user_id: Uuid,
    issued_at_ms: i64,
    at: OffsetDateTime,
    meta: &ClientMeta,
) -> Result<(), AppError> {
    let user_str = user_id.to_string();
    let mut tx = pool.begin().await?;
    let row: Option<LogoutUserRow> = sqlx::query_as(
        r#"SELECT "lockedAt" IS NOT NULL AS locked,
                  "deletedAt" IS NOT NULL AS deleted,
                  (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint AS "sessionsValidFromMs"
           FROM "User"
           WHERE id = $1::text::uuid
           FOR NO KEY UPDATE"#,
    )
    .bind(&user_str)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(row) = row else {
        tx.commit().await?;
        return Ok(());
    };
    if row.locked || row.deleted || is_session_revoked(row.sessions_valid_from_ms, issued_at_ms) {
        tx.commit().await?;
        return Ok(());
    }
    let already_logged_out: bool = sqlx::query_scalar(
        r#"SELECT EXISTS (
               SELECT 1 FROM "AuthEvent"
               WHERE "userId" = $1::text::uuid
                 AND kind = 'LOGOUT'::"AuthEventKind"
                 AND "sessionIssuedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           )"#,
    )
    .bind(&user_str)
    .bind(issued_at_ms)
    .fetch_one(&mut *tx)
    .await?;
    if already_logged_out {
        tx.commit().await?;
        return Ok(());
    }
    insert_auth_event(
        &mut *tx,
        user_id,
        AuthEventKind::Logout,
        at,
        meta,
        Some(issued_at_ms),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
