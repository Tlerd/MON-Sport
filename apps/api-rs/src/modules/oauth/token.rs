use serde::Serialize;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::access_tokens::service::hash_token;
use crate::modules::database::Clock;
use crate::shared::access_token::AccessTokenScope;
use crate::shared::convert::instant_ms;
use crate::shared::oauth::{
    OAUTH_ACCESS_TOKEN_PREFIX, OAUTH_ACCESS_TTL_SECONDS, OAUTH_REFRESH_TOKEN_PREFIX,
};

use super::connections::{Owner, is_live};
use super::exchange::exchange_code;
use super::form::Fields;
use super::helpers::{
    ACCESS_TTL_MS, MAX_TOKEN_LENGTH, REFRESH_IDLE_MS, REUSE_GRACE_MS, js_length, mint,
};

const INVALID_REQUEST: &str = "invalid_request";
pub const INVALID_GRANT: &str = "invalid_grant";

#[derive(Serialize)]
pub struct OAuthTokenResponse {
    access_token: String,
    token_type: &'static str,
    expires_in: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    scope: String,
}

pub enum TokenError {
    Grant(&'static str),
    Failed(AppError),
}

impl From<sqlx::Error> for TokenError {
    fn from(error: sqlx::Error) -> Self {
        Self::Failed(error.into())
    }
}

impl From<AppError> for TokenError {
    fn from(error: AppError) -> Self {
        Self::Failed(error)
    }
}

pub fn response(access: String, refresh: Option<String>, scope: String) -> OAuthTokenResponse {
    OAuthTokenResponse {
        access_token: access,
        token_type: "Bearer",
        expires_in: OAUTH_ACCESS_TTL_SECONDS,
        refresh_token: refresh,
        scope,
    }
}

pub fn required<'a>(form: &'a Fields, name: &str) -> Result<&'a str, TokenError> {
    form.get(name)
        .map(String::as_str)
        .filter(|value| !value.is_empty())
        .ok_or(TokenError::Grant(INVALID_REQUEST))
}

pub async fn issue(
    pool: &PgPool,
    clock: &dyn Clock,
    origin: &str,
    form: &Fields,
) -> Result<OAuthTokenResponse, TokenError> {
    match form.get("grant_type").map(String::as_str) {
        Some("authorization_code") => exchange_code(pool, clock, origin, form).await,
        Some("refresh_token") => refresh(pool, clock, origin, form).await,
        None => Err(TokenError::Grant(INVALID_REQUEST)),
        Some(_) => Err(TokenError::Grant("unsupported_grant_type")),
    }
}

#[derive(FromRow)]
struct RefreshRow {
    id: String,
    client_id: String,
    scope: AccessTokenScope,
    user_id: String,
    valid_from_ms: Option<i64>,
}

async fn refresh(
    pool: &PgPool,
    clock: &dyn Clock,
    origin: &str,
    form: &Fields,
) -> Result<OAuthTokenResponse, TokenError> {
    let presented = required(form, "refresh_token")?;
    let client_id = required(form, "client_id")?;
    let invalid = || TokenError::Grant(INVALID_GRANT);
    if js_length(presented) > MAX_TOKEN_LENGTH {
        return Err(invalid());
    }
    let expected = format!("{origin}/api/mcp");
    if form.get("resource").is_some_and(|sent| *sent != expected) {
        return Err(TokenError::Grant("invalid_target"));
    }

    let now_ms = instant_ms(clock.now())?;
    let old_hash = hash_token(presented);
    let row: Option<RefreshRow> = sqlx::query_as(
        r#"SELECT c.id::text AS id, c."clientId" AS client_id, c.scope, c."userId"::text AS user_id,
                  (EXTRACT(EPOCH FROM u."sessionsValidFrom") * 1000)::bigint AS valid_from_ms
           FROM "OAuthConnection" c JOIN "User" u ON u.id = c."userId"
           WHERE c."refreshTokenHash" = $1::text::bpchar"#,
    )
    .bind(&old_hash)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        revoke_reused(pool, &old_hash, now_ms).await?;
        return Err(invalid());
    };
    if row.client_id != client_id {
        return Err(invalid());
    }
    let owner = Owner {
        user_id: &row.user_id,
        now_ms,
        valid_from_ms: row.valid_from_ms,
    };
    if !is_live(pool, owner, &row.id, "refreshExpiresAt").await? {
        return Err(invalid());
    }

    let access = mint(OAUTH_ACCESS_TOKEN_PREFIX);
    let next = mint(OAUTH_REFRESH_TOKEN_PREFIX);
    let mut tx = pool.begin().await?;
    let rotated = sqlx::query(
        r#"UPDATE "OAuthConnection" SET "accessTokenHash" = $2,
           "accessExpiresAt" = to_timestamp($3::bigint::double precision / 1000)::timestamptz(3),
           "refreshTokenHash" = $4, "previousRefreshTokenHash" = $1,
           "refreshRotatedAt" = to_timestamp($5::bigint::double precision / 1000)::timestamptz(3),
           "refreshExpiresAt" = to_timestamp($6::bigint::double precision / 1000)::timestamptz(3)
           WHERE "refreshTokenHash" = $1::text::bpchar AND "revokedAt" IS NULL"#,
    )
    .bind(&old_hash)
    .bind(hash_token(&access))
    .bind(now_ms + ACCESS_TTL_MS)
    .bind(hash_token(&next))
    .bind(now_ms)
    .bind(now_ms + REFRESH_IDLE_MS)
    .execute(&mut *tx)
    .await?;
    if rotated.rows_affected() == 0 {
        tx.rollback().await?;
        revoke_reused(pool, &old_hash, now_ms).await?;
        return Err(invalid());
    }
    sqlx::query(
        r#"INSERT INTO "OAuthRefreshToken" (id, "connectionId", "tokenHash", "rotatedAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3, to_timestamp($4::bigint::double precision / 1000)::timestamptz(3))
           ON CONFLICT ("tokenHash") DO NOTHING"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(&row.id)
    .bind(&old_hash)
    .bind(now_ms)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let granted = match row.scope {
        AccessTokenScope::Book => "read book offline_access",
        AccessTokenScope::Read => "read offline_access",
    };
    Ok(response(access, Some(next), granted.to_owned()))
}

async fn revoke_reused(pool: &PgPool, old_hash: &str, now_ms: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE "OAuthConnection"
           SET "revokedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE "revokedAt" IS NULL
             AND (("previousRefreshTokenHash" = $1::text::bpchar
                   AND "refreshRotatedAt" <= to_timestamp($3::bigint::double precision / 1000)::timestamptz(3))
                  OR id IN (
                      SELECT "connectionId" FROM "OAuthRefreshToken"
                      WHERE "tokenHash" = $1::text::bpchar
                        AND "rotatedAt" <= to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)
                  ))"#,
    )
    .bind(old_hash)
    .bind(now_ms)
    .bind(now_ms - REUSE_GRACE_MS)
    .execute(pool)
    .await?;
    Ok(())
}
