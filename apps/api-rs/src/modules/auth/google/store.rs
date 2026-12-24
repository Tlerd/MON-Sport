use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::auth::compute_session_user;
use crate::shared::booking::{Role, SessionUser};
use crate::shared::convert::db_uuid;
use crate::shared::messages::LEGAL_DOCS_VERSION;

const COLUMNS: &str = r#"id::text AS id, name, phone, role, "consentVersion", "passwordHash", "googleSub",
    "lockedAt" IS NOT NULL AS locked, "deletedAt" IS NOT NULL AS deleted,
    "phoneVerifiedAt" IS NOT NULL AS verified,
    (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint AS "sessionsValidFromMs""#;

#[derive(sqlx::FromRow)]
pub(super) struct Account {
    pub id: String,
    pub name: String,
    pub phone: String,
    pub role: Role,
    #[sqlx(rename = "consentVersion")]
    pub consent_version: Option<String>,
    #[sqlx(rename = "passwordHash")]
    pub password_hash: Option<String>,
    #[sqlx(rename = "googleSub")]
    pub google_sub: Option<String>,
    pub locked: bool,
    pub deleted: bool,
    pub verified: bool,
    #[sqlx(rename = "sessionsValidFromMs")]
    pub sessions_valid_from_ms: Option<i64>,
}

impl Account {
    pub async fn by_id(pool: &PgPool, id: &str) -> Result<Option<Self>, sqlx::Error> {
        let sql = format!(r#"SELECT {COLUMNS} FROM "User" WHERE id = $1::text::uuid"#);
        sqlx::query_as(&sql).bind(id).fetch_optional(pool).await
    }

    pub async fn by_sub(pool: &PgPool, sub: &str) -> Result<Option<Self>, sqlx::Error> {
        let sql = format!(r#"SELECT {COLUMNS} FROM "User" WHERE "googleSub" = $1"#);
        sqlx::query_as(&sql).bind(sub).fetch_optional(pool).await
    }

    pub async fn mark_verified(
        conn: &mut PgConnection,
        id: &str,
        sub: &str,
        now_ms: i64,
    ) -> Result<Option<Self>, sqlx::Error> {
        let sql = format!(
            r#"UPDATE "User"
               SET "phoneVerifiedAt" = to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)
               WHERE id = $1::text::uuid AND "googleSub" = $2 AND "lockedAt" IS NULL AND "deletedAt" IS NULL
               RETURNING {COLUMNS}"#
        );
        sqlx::query_as(&sql)
            .bind(id)
            .bind(sub)
            .bind(now_ms)
            .fetch_optional(conn)
            .await
    }

    pub fn session_user(&self) -> Result<SessionUser, AppError> {
        Ok(compute_session_user(
            db_uuid(&self.id)?,
            self.name.clone(),
            self.role,
            self.consent_version.as_deref(),
        ))
    }
}

pub(super) struct NewAccount<'a> {
    pub name: &'a str,
    pub phone: &'a str,
    pub google_sub: &'a str,
    pub email: Option<&'a str>,
    pub phone_verified: bool,
    pub now_ms: i64,
}

impl NewAccount<'_> {
    pub async fn insert(&self, conn: &mut PgConnection) -> Result<SessionUser, sqlx::Error> {
        let id = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "User" (
                   id, name, phone, "googleSub", email, role, "consentAt", "consentVersion", "phoneVerifiedAt", "createdAt"
               ) VALUES (
                   $1::text::uuid, $2, $3, $4, $5, 'USER'::"Role",
                   to_timestamp($6::bigint::double precision / 1000)::timestamptz(3),
                   $7,
                   CASE WHEN $8 THEN to_timestamp($6::bigint::double precision / 1000)::timestamptz(3) ELSE NULL END,
                   to_timestamp($6::bigint::double precision / 1000)::timestamptz(3)
               )"#,
        )
        .bind(id.to_string())
        .bind(self.name)
        .bind(self.phone)
        .bind(self.google_sub)
        .bind(self.email)
        .bind(self.now_ms)
        .bind(LEGAL_DOCS_VERSION)
        .bind(self.phone_verified)
        .execute(conn)
        .await?;
        Ok(SessionUser {
            id,
            name: self.name.to_owned(),
            role: Role::User,
            consent_required: false,
        })
    }
}

pub(super) async fn phone_taken(pool: &PgPool, phone: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(r#"SELECT EXISTS (SELECT 1 FROM "User" WHERE phone = $1)"#)
        .bind(phone)
        .fetch_one(pool)
        .await
}

pub(super) async fn link(pool: &PgPool, id: &str, sub: &str) -> Result<bool, sqlx::Error> {
    let updated = sqlx::query(
        r#"UPDATE "User" SET "googleSub" = $2
           WHERE id = $1::text::uuid
             AND "googleSub" IS NULL
             AND "lockedAt" IS NULL
             AND "deletedAt" IS NULL"#,
    )
    .bind(id)
    .bind(sub)
    .execute(pool)
    .await?;
    Ok(updated.rows_affected() > 0)
}

pub(super) async fn unlink(pool: &PgPool, id: &str) -> Result<(), sqlx::Error> {
    sqlx::query(r#"UPDATE "User" SET "googleSub" = NULL WHERE id = $1::text::uuid"#)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
