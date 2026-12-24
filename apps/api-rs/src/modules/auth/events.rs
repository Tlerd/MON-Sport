use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AppError;
use crate::shared::convert::instant_ms;

use super::extract::ClientMeta;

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

pub async fn record_auth_event<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    kind: AuthEventKind,
    at: OffsetDateTime,
    meta: &ClientMeta,
) -> Result<(), AppError> {
    let id = Uuid::now_v7();
    let at_ms = instant_ms(at)?;
    sqlx::query(
        r#"INSERT INTO "AuthEvent" (id, "userId", kind, at, ip, "sourcePort")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::"AuthEventKind", to_timestamp($4::bigint::double precision / 1000)::timestamptz(3), $5, $6)"#,
    )
    .bind(id.to_string())
    .bind(user_id.to_string())
    .bind(kind.as_str())
    .bind(at_ms)
    .bind(&meta.ip)
    .bind(meta.source_port)
    .execute(executor)
    .await?;
    Ok(())
}
