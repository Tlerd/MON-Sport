use axum::http::StatusCode;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::access_tokens::service::hash_token;
use crate::modules::database::Clock;
use crate::shared::convert::instant_ms;
use crate::shared::messages::{
    MSG_OAUTH_DONE, MSG_OAUTH_EXPIRED, MSG_OAUTH_FULL, MSG_OAUTH_REQUEST_NOT_FOUND, OAUTH_DATA_READ,
};
use crate::shared::oauth::{
    MAX_ACTIVE_OAUTH_CONNECTIONS, OAuthConsentView, OAuthDecisionResponse, parse_scope, scope_parts,
};

use super::connections::{Owner, count_valid};
use super::fetcher::host_with_port;
use super::helpers::{CODE_TTL_MS, is_uuid, mint, redirect_url};

#[derive(FromRow)]
struct RequestRow {
    client_id: String,
    client_name: String,
    redirect_uri: String,
    scope: String,
    state: Option<String>,
    expires_ms: i64,
    answered: bool,
}

const REQUEST_SELECT: &str = r#"SELECT "clientId" AS client_id, "clientName" AS client_name, "redirectUri" AS redirect_uri, scope, state,
    (EXTRACT(EPOCH FROM "expiresAt") * 1000)::bigint AS expires_ms,
    ("userId" IS NOT NULL OR "codeHash" IS NOT NULL OR "deniedAt" IS NOT NULL) AS answered
    FROM "OAuthRequest" WHERE id = $1::text::uuid"#;

fn missing() -> AppError {
    AppError::not_found(MSG_OAUTH_REQUEST_NOT_FOUND)
}

fn open(row: Option<RequestRow>, now_ms: i64) -> Result<RequestRow, AppError> {
    let row = row.ok_or_else(missing)?;
    if row.expires_ms <= now_ms {
        return Err(AppError::nestjs(
            StatusCode::GONE,
            "Gone",
            MSG_OAUTH_EXPIRED,
        ));
    }
    if row.answered {
        return Err(AppError::conflict_nestjs(MSG_OAUTH_DONE));
    }
    Ok(row)
}

pub async fn consent(
    pool: &PgPool,
    clock: &dyn Clock,
    raw_id: &str,
) -> Result<OAuthConsentView, AppError> {
    if !is_uuid(raw_id) {
        return Err(missing());
    }
    let row: Option<RequestRow> = sqlx::query_as(REQUEST_SELECT)
        .bind(raw_id)
        .fetch_optional(pool)
        .await?;
    let row = open(row, instant_ms(clock.now())?)?;
    let client_host = host_with_port(&row.client_id).ok_or_else(|| {
        AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
    })?;
    let book = scope_parts(&row.scope).any(|part| part == "book");
    Ok(OAuthConsentView {
        client_name: row.client_name,
        client_host,
        scopes: if book {
            vec!["read", "book"]
        } else {
            vec!["read"]
        },
        data_read: OAUTH_DATA_READ,
    })
}

async fn lock_open(
    tx: &mut Transaction<'_, Postgres>,
    raw_id: &str,
    now_ms: i64,
) -> Result<RequestRow, AppError> {
    let row: Option<RequestRow> = sqlx::query_as(&format!("{REQUEST_SELECT} FOR UPDATE"))
        .bind(raw_id)
        .fetch_optional(&mut **tx)
        .await?;
    open(row, now_ms)
}

fn decided(
    row: &RequestRow,
    first: (&str, &str),
    origin: &str,
) -> Result<OAuthDecisionResponse, AppError> {
    let params = [
        (first.0, Some(first.1)),
        ("state", row.state.as_deref()),
        ("iss", Some(origin)),
    ];
    let redirect_to = redirect_url(&row.redirect_uri, &params).ok_or_else(|| {
        AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
    })?;
    Ok(OAuthDecisionResponse { redirect_to })
}

pub async fn approve(
    pool: &PgPool,
    clock: &dyn Clock,
    origin: &str,
    user_id: Uuid,
    raw_id: &str,
    wants_book: bool,
) -> Result<OAuthDecisionResponse, AppError> {
    if !is_uuid(raw_id) {
        return Err(missing());
    }
    let now_ms = instant_ms(clock.now())?;
    let user = user_id.to_string();
    let mut tx = pool.begin().await?;
    let row = lock_open(&mut tx, raw_id, now_ms).await?;
    let valid_from_ms: Option<Option<i64>> = sqlx::query_scalar(
        r#"SELECT (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint FROM "User" WHERE id = $1::text::uuid FOR NO KEY UPDATE"#,
    )
    .bind(&user)
    .fetch_optional(&mut *tx)
    .await?;
    let owner = Owner {
        user_id: &user,
        now_ms,
        valid_from_ms: valid_from_ms.flatten(),
    };
    let connections = count_valid(&mut tx, owner).await?;
    let pending: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*) FROM "OAuthRequest" WHERE "userId" = $1::text::uuid AND "codeHash" IS NOT NULL
           AND "codeUsedAt" IS NULL AND "codeExpiresAt" > to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)"#,
    )
    .bind(&user)
    .bind(now_ms)
    .fetch_one(&mut *tx)
    .await?;
    if connections + pending >= MAX_ACTIVE_OAUTH_CONNECTIONS {
        return Err(AppError::conflict_nestjs(MSG_OAUTH_FULL));
    }

    let asked = parse_scope(&row.scope);
    let mut granted = "read".to_owned();
    if wants_book && scope_parts(&row.scope).any(|part| part == "book") {
        granted.push_str(" book");
    }
    if asked.offline {
        granted.push_str(" offline_access");
    }
    let code = mint("");
    sqlx::query(
        r#"UPDATE "OAuthRequest" SET "userId" = $2::text::uuid, "grantedScope" = $3, "codeHash" = $4,
           "codeExpiresAt" = to_timestamp($5::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid"#,
    )
    .bind(raw_id)
    .bind(&user)
    .bind(&granted)
    .bind(hash_token(&code))
    .bind(now_ms + CODE_TTL_MS)
    .execute(&mut *tx)
    .await?;
    let response = decided(&row, ("code", &code), origin)?;
    tx.commit().await?;
    Ok(response)
}

pub async fn deny(
    pool: &PgPool,
    clock: &dyn Clock,
    origin: &str,
    raw_id: &str,
) -> Result<OAuthDecisionResponse, AppError> {
    if !is_uuid(raw_id) {
        return Err(missing());
    }
    let now_ms = instant_ms(clock.now())?;
    let mut tx = pool.begin().await?;
    let row = lock_open(&mut tx, raw_id, now_ms).await?;
    sqlx::query(
        r#"UPDATE "OAuthRequest" SET "deniedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid AND "codeHash" IS NULL"#,
    )
    .bind(raw_id)
    .bind(now_ms)
    .execute(&mut *tx)
    .await?;
    let response = decided(&row, ("error", "access_denied"), origin)?;
    tx.commit().await?;
    Ok(response)
}
