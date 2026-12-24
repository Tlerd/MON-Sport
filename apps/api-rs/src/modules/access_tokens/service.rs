use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::access_token::{
    ACCESS_TOKEN_PREFIX, AccessTokenScope, AccessTokenView, CreateAccessTokenInput,
    CreateAccessTokenResponse, MAX_ACTIVE_ACCESS_TOKENS,
};
use crate::shared::booking::Role;
use crate::shared::convert::{db_uuid, instant_ms, iso_from_ms, iso_from_ms_opt};
use crate::shared::messages::{MSG_TOKEN_LIMIT, MSG_TOKEN_NOT_FOUND};

const MAX_SECRET_LENGTH: usize = 100;
const LAST_USED_STEP_MS: i64 = 60_000;
const DAY_MS: i64 = 86_400_000;

const TOKEN_COLUMNS: &str = r#"id::text AS id, name, scope, prefix, (EXTRACT(EPOCH FROM "createdAt") * 1000)::bigint AS "createdMs", (EXTRACT(EPOCH FROM "expiresAt") * 1000)::bigint AS "expiresMs", (EXTRACT(EPOCH FROM "lastUsedAt") * 1000)::bigint AS "lastUsedMs""#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessTokenContext {
    pub user_id: Uuid,
    pub role: Role,
    pub scope: AccessTokenScope,
}

#[derive(FromRow)]
struct TokenRow {
    id: String,
    name: String,
    scope: AccessTokenScope,
    prefix: String,
    #[sqlx(rename = "createdMs")]
    created_ms: i64,
    #[sqlx(rename = "expiresMs")]
    expires_ms: i64,
    #[sqlx(rename = "lastUsedMs")]
    last_used_ms: Option<i64>,
}

impl TokenRow {
    fn view(&self) -> Result<AccessTokenView, AppError> {
        Ok(AccessTokenView {
            id: db_uuid(&self.id)?,
            name: self.name.clone(),
            scope: self.scope,
            prefix: self.prefix.clone(),
            created_at: iso_from_ms(self.created_ms)?,
            expires_at: iso_from_ms(self.expires_ms)?,
            last_used_at: iso_from_ms_opt(self.last_used_ms)?,
        })
    }
}

#[derive(FromRow)]
struct AuthTokenRow {
    id: String,
    #[sqlx(rename = "userId")]
    user_id: String,
    scope: AccessTokenScope,
    #[sqlx(rename = "createdMs")]
    created_ms: i64,
    #[sqlx(rename = "expiresMs")]
    expires_ms: i64,
    #[sqlx(rename = "lastUsedMs")]
    last_used_ms: Option<i64>,
    revoked: bool,
    role: Role,
    locked: bool,
    deleted: bool,
    #[sqlx(rename = "sessionsValidFromMs")]
    sessions_valid_from_ms: Option<i64>,
}

pub fn hash_token(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}

fn is_hyphenated_uuid(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(idx, &b)| {
            if matches!(idx, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

pub async fn list(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
) -> Result<Vec<AccessTokenView>, AppError> {
    let now_ms = instant_ms(clock.now())?;
    let user_str = user_id.to_string();
    let sessions_valid_from_ms: Option<i64> = sqlx::query_scalar::<_, Option<i64>>(
        r#"SELECT (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint FROM "User" WHERE id = $1::text::uuid"#,
    )
    .bind(&user_str)
    .fetch_optional(pool)
    .await?
    .flatten();

    let sql = format!(
        r#"SELECT {TOKEN_COLUMNS} FROM "AccessToken"
           WHERE "userId" = $1::text::uuid
             AND "revokedAt" IS NULL
             AND "expiresAt" > to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
             AND ($3::bigint IS NULL OR "createdAt" >= to_timestamp($3::bigint::double precision / 1000)::timestamptz(3))
           ORDER BY "createdAt" DESC, id DESC"#
    );
    let rows: Vec<TokenRow> = sqlx::query_as(&sql)
        .bind(&user_str)
        .bind(now_ms)
        .bind(sessions_valid_from_ms)
        .fetch_all(pool)
        .await?;
    rows.iter().map(TokenRow::view).collect()
}

pub async fn create(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
    input: &CreateAccessTokenInput,
) -> Result<CreateAccessTokenResponse, AppError> {
    let now_ms = instant_ms(clock.now())?;
    let user_str = user_id.to_string();
    let mut tx = pool.begin().await?;
    let sessions_valid_from_ms: Option<i64> = sqlx::query_scalar::<_, Option<i64>>(
        r#"SELECT (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint FROM "User" WHERE id = $1::text::uuid FOR NO KEY UPDATE"#,
    )
    .bind(&user_str)
    .fetch_optional(&mut *tx)
    .await?
    .flatten();

    let active: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM "AccessToken"
           WHERE "userId" = $1::text::uuid
             AND "revokedAt" IS NULL
             AND "expiresAt" > to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
             AND ($3::bigint IS NULL OR "createdAt" >= to_timestamp($3::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(&user_str)
    .bind(now_ms)
    .bind(sessions_valid_from_ms)
    .fetch_one(&mut *tx)
    .await?;

    if active >= MAX_ACTIVE_ACCESS_TOKENS {
        return Err(AppError::conflict_nestjs(MSG_TOKEN_LIMIT));
    }

    let mut random = [0u8; 32];
    OsRng.fill_bytes(&mut random);
    let secret = format!("{ACCESS_TOKEN_PREFIX}{}", URL_SAFE_NO_PAD.encode(random));
    let prefix = secret[..12].to_owned();
    let token_hash = hash_token(&secret);
    let expires_ms = now_ms + i64::from(input.expires_in_days) * DAY_MS;

    let sql = format!(
        r#"INSERT INTO "AccessToken" (id, "userId", name, scope, prefix, "tokenHash", "createdAt", "expiresAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3, $4::text::"AccessTokenScope", $5, $6,
                   to_timestamp($7::bigint::double precision / 1000)::timestamptz(3),
                   to_timestamp($8::bigint::double precision / 1000)::timestamptz(3))
           RETURNING {TOKEN_COLUMNS}"#
    );
    let row: TokenRow = sqlx::query_as(&sql)
        .bind(Uuid::now_v7().to_string())
        .bind(&user_str)
        .bind(&input.name)
        .bind(input.scope.as_str())
        .bind(&prefix)
        .bind(&token_hash)
        .bind(now_ms)
        .bind(expires_ms)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(CreateAccessTokenResponse {
        token: row.view()?,
        secret,
    })
}

pub async fn revoke(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
    raw_id: &str,
) -> Result<(), AppError> {
    if !is_hyphenated_uuid(raw_id) {
        return Err(AppError::not_found(MSG_TOKEN_NOT_FOUND));
    }
    let now_ms = instant_ms(clock.now())?;
    let res = sqlx::query(
        r#"UPDATE "AccessToken"
           SET "revokedAt" = to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid AND "userId" = $2::text::uuid AND "revokedAt" IS NULL"#,
    )
    .bind(raw_id)
    .bind(user_id.to_string())
    .bind(now_ms)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found(MSG_TOKEN_NOT_FOUND));
    }
    Ok(())
}

pub async fn authenticate(
    pool: &PgPool,
    clock: &dyn Clock,
    secret: &str,
) -> Result<Option<AccessTokenContext>, AppError> {
    if !secret.starts_with(ACCESS_TOKEN_PREFIX) || secret.encode_utf16().count() > MAX_SECRET_LENGTH
    {
        return Ok(None);
    }
    let token_hash = hash_token(secret);
    let row: Option<AuthTokenRow> = sqlx::query_as(
        r#"SELECT t.id::text AS id, t."userId"::text AS "userId", t.scope,
                  (EXTRACT(EPOCH FROM t."createdAt") * 1000)::bigint AS "createdMs",
                  (EXTRACT(EPOCH FROM t."expiresAt") * 1000)::bigint AS "expiresMs",
                  (EXTRACT(EPOCH FROM t."lastUsedAt") * 1000)::bigint AS "lastUsedMs",
                  t."revokedAt" IS NOT NULL AS revoked,
                  u.role,
                  u."lockedAt" IS NOT NULL AS locked,
                  u."deletedAt" IS NOT NULL AS deleted,
                  (EXTRACT(EPOCH FROM u."sessionsValidFrom") * 1000)::bigint AS "sessionsValidFromMs"
           FROM "AccessToken" t
           JOIN "User" u ON u.id = t."userId"
           WHERE t."tokenHash" = $1::text::bpchar"#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };
    let now_ms = instant_ms(clock.now())?;
    let valid = row.role == Role::User
        && !row.locked
        && !row.deleted
        && !row.revoked
        && row.expires_ms > now_ms
        && row
            .sessions_valid_from_ms
            .is_none_or(|valid_from_ms| row.created_ms >= valid_from_ms);
    if !valid {
        return Ok(None);
    }
    if row
        .last_used_ms
        .is_none_or(|last_ms| now_ms - last_ms > LAST_USED_STEP_MS)
    {
        sqlx::query(
            r#"UPDATE "AccessToken"
               SET "lastUsedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
               WHERE id = $1::text::uuid"#,
        )
        .bind(&row.id)
        .bind(now_ms)
        .execute(pool)
        .await?;
    }
    Ok(Some(AccessTokenContext {
        user_id: db_uuid(&row.user_id)?,
        role: row.role,
        scope: row.scope,
    }))
}
