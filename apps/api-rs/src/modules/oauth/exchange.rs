use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use crate::modules::access_tokens::service::hash_token;
use crate::modules::database::Clock;
use crate::shared::access_token::AccessTokenScope;
use crate::shared::convert::instant_ms;
use crate::shared::oauth::{
    MAX_ACTIVE_OAUTH_CONNECTIONS, OAUTH_ACCESS_TOKEN_PREFIX, OAUTH_REFRESH_TOKEN_PREFIX,
    parse_scope,
};

use super::connections::{Owner, count_valid};
use super::form::Fields;
use super::helpers::{
    ACCESS_TTL_MS, CODE_TTL_MS, MAX_TOKEN_LENGTH, REFRESH_IDLE_MS, js_length, mint,
};
use super::token::{INVALID_GRANT, OAuthTokenResponse, TokenError, required, response};

fn is_verifier(value: &str) -> bool {
    (43..=128).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'~' | b'-'))
}

fn matches_challenge(verifier: &str, challenge: &str) -> bool {
    let computed = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    bool::from(computed.as_bytes().ct_eq(challenge.as_bytes()))
}

#[derive(FromRow)]
struct CodeRow {
    id: String,
    user_id: Option<String>,
    granted_scope: Option<String>,
    code_expires_ms: Option<i64>,
    used: bool,
    connection_id: Option<String>,
    client_id: String,
    client_name: String,
    redirect_uri: String,
    resource: String,
    challenge: String,
}

struct Grant<'a> {
    row: &'a CodeRow,
    user_id: &'a str,
    approved_at_ms: i64,
    now_ms: i64,
    scope: AccessTokenScope,
    access: &'a str,
    refresh: Option<&'a str>,
}

pub async fn exchange_code(
    pool: &PgPool,
    clock: &dyn Clock,
    origin: &str,
    form: &Fields,
) -> Result<OAuthTokenResponse, TokenError> {
    let code = required(form, "code")?;
    let redirect_uri = required(form, "redirect_uri")?;
    let client_id = required(form, "client_id")?;
    let verifier = required(form, "code_verifier")?;
    let resource = required(form, "resource")?;
    let invalid = || TokenError::Grant(INVALID_GRANT);
    if js_length(code) > MAX_TOKEN_LENGTH || !is_verifier(verifier) {
        return Err(invalid());
    }

    let now_ms = instant_ms(clock.now())?;
    let row: Option<CodeRow> = sqlx::query_as(
        r#"SELECT id::text AS id, "userId"::text AS user_id, "grantedScope" AS granted_scope,
                  (EXTRACT(EPOCH FROM "codeExpiresAt") * 1000)::bigint AS code_expires_ms,
                  "codeUsedAt" IS NOT NULL AS used, "connectionId"::text AS connection_id,
                  "clientId" AS client_id, "clientName" AS client_name,
                  "redirectUri" AS redirect_uri, resource, "codeChallenge" AS challenge
           FROM "OAuthRequest" WHERE "codeHash" = $1::text::bpchar"#,
    )
    .bind(hash_token(code))
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(invalid)?;
    let (Some(user_id), Some(granted), Some(expires_ms)) = (
        row.user_id.as_deref(),
        row.granted_scope
            .as_deref()
            .filter(|scope| !scope.is_empty()),
        row.code_expires_ms,
    ) else {
        return Err(invalid());
    };
    let other_grant = row.redirect_uri != redirect_uri
        || row.client_id != client_id
        || row.resource != resource
        || resource != format!("{origin}/api/mcp");
    if other_grant || !matches_challenge(verifier, &row.challenge) {
        return Err(invalid());
    }
    if row.used {
        if let Some(connection_id) = row.connection_id.as_deref() {
            revoke_connection(pool, connection_id, now_ms).await?;
        }
        return Err(invalid());
    }
    if expires_ms <= now_ms {
        return Err(invalid());
    }

    let scope = parse_scope(granted);
    let access = mint(OAUTH_ACCESS_TOKEN_PREFIX);
    let refresh = scope.offline.then(|| mint(OAUTH_REFRESH_TOKEN_PREFIX));
    connect(
        pool,
        &Grant {
            row: &row,
            user_id,
            approved_at_ms: expires_ms - CODE_TTL_MS,
            now_ms,
            scope: scope.access,
            access: &access,
            refresh: refresh.as_deref(),
        },
    )
    .await?;
    Ok(response(access, refresh, granted.to_owned()))
}

#[derive(FromRow)]
struct LockedUser {
    valid_from_ms: Option<i64>,
    locked: bool,
    deleted: bool,
}

async fn connect(pool: &PgPool, grant: &Grant<'_>) -> Result<(), TokenError> {
    let invalid = || TokenError::Grant(INVALID_GRANT);
    let mut tx = pool.begin().await?;
    let used = sqlx::query(
        r#"UPDATE "OAuthRequest" SET "codeUsedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid AND "codeUsedAt" IS NULL"#,
    )
    .bind(&grant.row.id)
    .bind(grant.now_ms)
    .execute(&mut *tx)
    .await?;
    if used.rows_affected() == 0 {
        tx.rollback().await?;
        revoke_connection_by_request(pool, &grant.row.id, grant.now_ms).await?;
        return Err(invalid());
    }
    let user: Option<LockedUser> = sqlx::query_as(
        r#"SELECT (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint AS valid_from_ms,
                  "lockedAt" IS NOT NULL AS locked, "deletedAt" IS NOT NULL AS deleted
           FROM "User" WHERE id = $1::text::uuid FOR NO KEY UPDATE"#,
    )
    .bind(grant.user_id)
    .fetch_optional(&mut *tx)
    .await?;
    let user = user
        .filter(|u| !u.locked && !u.deleted)
        .ok_or_else(invalid)?;
    if user
        .valid_from_ms
        .is_some_and(|from| grant.approved_at_ms < from)
    {
        return Err(invalid());
    }
    let owner = Owner {
        user_id: grant.user_id,
        now_ms: grant.now_ms,
        valid_from_ms: user.valid_from_ms,
    };
    if count_valid(&mut tx, owner).await? >= MAX_ACTIVE_OAUTH_CONNECTIONS {
        return Err(invalid());
    }
    let id = Uuid::now_v7().to_string();
    sqlx::query(
        r#"INSERT INTO "OAuthConnection" (id, "userId", "clientId", "clientName", scope, "accessTokenHash", "accessExpiresAt", "refreshTokenHash", "refreshExpiresAt", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3, $4, $5::text::"AccessTokenScope", $6,
                   to_timestamp($7::bigint::double precision / 1000)::timestamptz(3), $8,
                   to_timestamp($9::bigint::double precision / 1000)::timestamptz(3),
                   to_timestamp($10::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(&id)
    .bind(grant.user_id)
    .bind(&grant.row.client_id)
    .bind(&grant.row.client_name)
    .bind(grant.scope.as_str())
    .bind(hash_token(grant.access))
    .bind(grant.now_ms + ACCESS_TTL_MS)
    .bind(grant.refresh.map(hash_token))
    .bind(grant.refresh.map(|_| grant.now_ms + REFRESH_IDLE_MS))
    .bind(grant.now_ms)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"UPDATE "OAuthRequest" SET "connectionId" = $2::text::uuid WHERE id = $1::text::uuid"#,
    )
    .bind(&grant.row.id)
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

async fn revoke_connection(
    pool: &PgPool,
    connection_id: &str,
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE "OAuthConnection"
           SET "revokedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid AND "revokedAt" IS NULL"#,
    )
    .bind(connection_id)
    .bind(now_ms)
    .execute(pool)
    .await?;
    Ok(())
}

async fn revoke_connection_by_request(
    pool: &PgPool,
    request_id: &str,
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE "OAuthConnection" c
           SET "revokedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           FROM "OAuthRequest" r
           WHERE r.id = $1::text::uuid AND c.id = r."connectionId" AND c."revokedAt" IS NULL"#,
    )
    .bind(request_id)
    .bind(now_ms)
    .execute(pool)
    .await?;
    Ok(())
}
