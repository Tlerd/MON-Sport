use std::marker::PhantomData;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::shared::booking::{Role, SessionUser};
use crate::shared::booking_time::to_unix_ms;
use crate::shared::messages::{LEGAL_DOCS_VERSION, MSG_FORBIDDEN, MSG_UNAUTHORIZED};

use super::session::{SESSION_COOKIE, cookie_value_from_headers, read_session};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub name: String,
    pub role: Role,
    pub consent_required: bool,
    pub staff_venue_id: Option<Uuid>,
}

impl AuthUser {
    pub fn to_session_user(&self) -> SessionUser {
        SessionUser {
            id: self.id,
            name: self.name.clone(),
            role: self.role,
            consent_required: self.consent_required,
        }
    }
}

pub fn compute_session_user(
    id: Uuid,
    name: String,
    role: Role,
    consent_version: Option<&str>,
) -> SessionUser {
    SessionUser {
        id,
        name,
        role,
        consent_required: role != Role::Admin && consent_version != Some(LEGAL_DOCS_VERSION),
    }
}

pub fn is_session_revoked(sessions_valid_from_ms: Option<i64>, issued_at_ms: i64) -> bool {
    sessions_valid_from_ms.is_some_and(|valid_from_ms| issued_at_ms < valid_from_ms)
}

#[derive(sqlx::FromRow)]
struct GuardUserRow {
    id: String,
    name: String,
    role: Role,
    #[sqlx(rename = "consentVersion")]
    consent_version: Option<String>,
    #[sqlx(rename = "staffVenueId")]
    staff_venue_id: Option<String>,
    locked: bool,
    deleted: bool,
    #[sqlx(rename = "sessionsValidFromMs")]
    sessions_valid_from_ms: Option<i64>,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let cookie = cookie_value_from_headers(&parts.headers, SESSION_COOKIE);
        let now_ms = i64::try_from(to_unix_ms(state.clock.now()))
            .map_err(|_| AppError::unauthorized(MSG_UNAUTHORIZED))?;
        let session = read_session(&state.auth.session_secret, cookie.as_deref(), now_ms)
            .ok_or_else(|| AppError::unauthorized(MSG_UNAUTHORIZED))?;
        let user_uuid = Uuid::parse_str(&session.user_id)
            .map_err(|_| AppError::unauthorized(MSG_UNAUTHORIZED))?;

        let row: Option<GuardUserRow> = sqlx::query_as(
            r#"SELECT id::text, name, role, "consentVersion", "staffVenueId"::text,
                      "lockedAt" IS NOT NULL AS locked,
                      "deletedAt" IS NOT NULL AS deleted,
                      (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint AS "sessionsValidFromMs"
               FROM "User"
               WHERE id = $1::text::uuid"#,
        )
        .bind(user_uuid.to_string())
        .fetch_optional(&state.db)
        .await?;

        let row = row.ok_or_else(|| AppError::unauthorized(MSG_UNAUTHORIZED))?;
        let revoked = is_session_revoked(row.sessions_valid_from_ms, session.issued_at_ms);
        if row.locked || row.deleted || revoked {
            return Err(AppError::unauthorized(MSG_UNAUTHORIZED));
        }

        let id = Uuid::parse_str(&row.id)
            .map_err(|err| AppError::Db(sqlx::Error::Decode(Box::new(err))))?;
        let staff_venue_id = row
            .staff_venue_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|err| AppError::Db(sqlx::Error::Decode(Box::new(err))))?;
        let consent_required =
            row.role != Role::Admin && row.consent_version.as_deref() != Some(LEGAL_DOCS_VERSION);

        Ok(Self {
            id,
            name: row.name,
            role: row.role,
            consent_required,
            staff_venue_id,
        })
    }
}

pub trait RolePolicy: Send + Sync + 'static {
    fn allows(role: Role) -> bool;
}

pub struct OwnerUserStaff;

impl RolePolicy for OwnerUserStaff {
    fn allows(role: Role) -> bool {
        matches!(role, Role::Owner | Role::User | Role::Staff)
    }
}

pub struct OwnerOnly;

impl RolePolicy for OwnerOnly {
    fn allows(role: Role) -> bool {
        matches!(role, Role::Owner)
    }
}

pub struct OwnerOrStaff;

impl RolePolicy for OwnerOrStaff {
    fn allows(role: Role) -> bool {
        matches!(role, Role::Owner | Role::Staff)
    }
}

pub struct AdminOnly;

impl RolePolicy for AdminOnly {
    fn allows(role: Role) -> bool {
        matches!(role, Role::Admin)
    }
}

pub struct UserOnly;

impl RolePolicy for UserOnly {
    fn allows(role: Role) -> bool {
        matches!(role, Role::User)
    }
}

pub struct UserOwnerAdmin;

impl RolePolicy for UserOwnerAdmin {
    fn allows(role: Role) -> bool {
        matches!(role, Role::User | Role::Owner | Role::Admin)
    }
}

pub struct RoleGuard<P>(pub AuthUser, pub PhantomData<P>);

impl<P: RolePolicy> FromRequestParts<AppState> for RoleGuard<P> {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if !P::allows(user.role) {
            return Err(AppError::forbidden(MSG_FORBIDDEN));
        }
        Ok(Self(user, PhantomData))
    }
}
