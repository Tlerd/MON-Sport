use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::access_token::AccessTokenScope;
use crate::shared::booking::Role;
use crate::shared::convert::{db_uuid, instant_ms, iso_from_ms, iso_from_ms_opt};
use crate::shared::messages::MSG_OAUTH_CONNECTION_NOT_FOUND;
use crate::shared::oauth::{OAUTH_ACCESS_TOKEN_PREFIX, OAuthConnectionView};

use super::helpers::{CONNECTION_MAX_MS, LAST_USED_STEP_MS, MAX_TOKEN_LENGTH, is_uuid, js_length};
use crate::modules::access_tokens::service::hash_token;

const VALID: &str = r#"c."userId" = $1::text::uuid
    AND c."revokedAt" IS NULL
    AND c."createdAt" > to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)
    AND ($4::bigint IS NULL OR c."createdAt" >= to_timestamp($4::bigint::double precision / 1000)::timestamptz(3))
    AND EXISTS (SELECT 1 FROM "User" u WHERE u.id = c."userId" AND u."lockedAt" IS NULL AND u."deletedAt" IS NULL)
    AND (c."accessExpiresAt" > to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
         OR (c."refreshTokenHash" IS NOT NULL AND c."refreshExpiresAt" > to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)))"#;

#[derive(Debug, Clone, Copy)]
pub struct Owner<'a> {
    pub user_id: &'a str,
    pub now_ms: i64,
    pub valid_from_ms: Option<i64>,
}

pub async fn count_valid(conn: &mut PgConnection, owner: Owner<'_>) -> Result<i64, sqlx::Error> {
    let sql = format!(r#"SELECT COUNT(*) FROM "OAuthConnection" c WHERE {VALID}"#);
    sqlx::query_scalar(&sql)
        .bind(owner.user_id)
        .bind(owner.now_ms)
        .bind(owner.now_ms - CONNECTION_MAX_MS)
        .bind(owner.valid_from_ms)
        .fetch_one(conn)
        .await
}

pub async fn is_live(
    pool: &PgPool,
    owner: Owner<'_>,
    id: &str,
    expiry_column: &'static str,
) -> Result<bool, sqlx::Error> {
    let sql = format!(
        r#"SELECT COUNT(*) FROM "OAuthConnection" c WHERE c.id = $5::text::uuid
           AND c."{expiry_column}" > to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           AND {VALID}"#
    );
    let count: i64 = sqlx::query_scalar(&sql)
        .bind(owner.user_id)
        .bind(owner.now_ms)
        .bind(owner.now_ms - CONNECTION_MAX_MS)
        .bind(owner.valid_from_ms)
        .bind(id)
        .fetch_one(pool)
        .await?;
    Ok(count > 0)
}

async fn sessions_valid_from(pool: &PgPool, user_id: &str) -> Result<Option<i64>, sqlx::Error> {
    let row: Option<Option<i64>> = sqlx::query_scalar(
        r#"SELECT (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint FROM "User" WHERE id = $1::text::uuid"#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.flatten())
}

#[derive(FromRow)]
struct ViewRow {
    id: String,
    client_name: String,
    scope: AccessTokenScope,
    created_ms: i64,
    last_used_ms: Option<i64>,
}

pub async fn list(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
) -> Result<Vec<OAuthConnectionView>, AppError> {
    let now_ms = instant_ms(clock.now())?;
    let user = user_id.to_string();
    let valid_from_ms = sessions_valid_from(pool, &user).await?;
    let sql = format!(
        r#"SELECT c.id::text AS id, c."clientName" AS client_name, c.scope,
                  (EXTRACT(EPOCH FROM c."createdAt") * 1000)::bigint AS created_ms,
                  (EXTRACT(EPOCH FROM c."lastUsedAt") * 1000)::bigint AS last_used_ms
           FROM "OAuthConnection" c WHERE {VALID}
           ORDER BY c."createdAt" DESC, c.id DESC"#
    );
    let rows: Vec<ViewRow> = sqlx::query_as(&sql)
        .bind(&user)
        .bind(now_ms)
        .bind(now_ms - CONNECTION_MAX_MS)
        .bind(valid_from_ms)
        .fetch_all(pool)
        .await?;
    rows.into_iter()
        .map(|row| {
            Ok(OAuthConnectionView {
                id: db_uuid(&row.id)?,
                client_name: row.client_name,
                scope: row.scope,
                created_at: iso_from_ms(row.created_ms)?,
                last_used_at: iso_from_ms_opt(row.last_used_ms)?,
            })
        })
        .collect()
}

pub async fn revoke(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
    raw_id: &str,
) -> Result<(), AppError> {
    let missing = || AppError::not_found(MSG_OAUTH_CONNECTION_NOT_FOUND);
    if !is_uuid(raw_id) {
        return Err(missing());
    }
    let now_ms = instant_ms(clock.now())?;
    let user = user_id.to_string();
    let valid_from_ms = sessions_valid_from(pool, &user).await?;
    let sql = format!(
        r#"UPDATE "OAuthConnection" c SET "revokedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE c.id = $5::text::uuid AND {VALID}"#
    );
    let done = sqlx::query(&sql)
        .bind(&user)
        .bind(now_ms)
        .bind(now_ms - CONNECTION_MAX_MS)
        .bind(valid_from_ms)
        .bind(raw_id)
        .execute(pool)
        .await?;
    if done.rows_affected() == 0 {
        return Err(missing());
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthContext {
    pub user_id: Uuid,
    pub role: Role,
    pub scope: AccessTokenScope,
}

#[derive(FromRow)]
struct AccessRow {
    id: String,
    user_id: String,
    role: Role,
    scope: AccessTokenScope,
    valid_from_ms: Option<i64>,
    last_used_ms: Option<i64>,
}

pub async fn authenticate(
    pool: &PgPool,
    clock: &dyn Clock,
    access_token: &str,
) -> Result<Option<OAuthContext>, AppError> {
    if !access_token.starts_with(OAUTH_ACCESS_TOKEN_PREFIX)
        || js_length(access_token) > MAX_TOKEN_LENGTH
    {
        return Ok(None);
    }
    let row: Option<AccessRow> = sqlx::query_as(
        r#"SELECT c.id::text AS id, c."userId"::text AS user_id, u.role, c.scope,
                  (EXTRACT(EPOCH FROM u."sessionsValidFrom") * 1000)::bigint AS valid_from_ms,
                  (EXTRACT(EPOCH FROM c."lastUsedAt") * 1000)::bigint AS last_used_ms
           FROM "OAuthConnection" c JOIN "User" u ON u.id = c."userId"
           WHERE c."accessTokenHash" = $1::text::bpchar"#,
    )
    .bind(hash_token(access_token))
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let now_ms = instant_ms(clock.now())?;
    let owner = Owner {
        user_id: &row.user_id,
        now_ms,
        valid_from_ms: row.valid_from_ms,
    };
    if !is_live(pool, owner, &row.id, "accessExpiresAt").await? {
        return Ok(None);
    }
    if row
        .last_used_ms
        .is_none_or(|last| now_ms - last > LAST_USED_STEP_MS)
    {
        sqlx::query(
            r#"UPDATE "OAuthConnection" SET "lastUsedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
               WHERE id = $1::text::uuid"#,
        )
        .bind(&row.id)
        .bind(now_ms)
        .execute(pool)
        .await?;
    }
    Ok(Some(OAuthContext {
        user_id: db_uuid(&row.user_id)?,
        role: row.role,
        scope: row.scope,
    }))
}
