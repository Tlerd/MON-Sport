use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::is_unique_violation;
use crate::shared::account::RegisterRequest;
use crate::shared::booking::{Role, SessionUser};
use crate::shared::booking_time::to_unix_ms;
use crate::shared::messages::{LEGAL_DOCS_VERSION, MSG_INVALID, MSG_PHONE_TAKEN};

use super::passwords::Passwords;

pub async fn create_user(
    pool: &PgPool,
    passwords: &Passwords,
    input: &RegisterRequest,
    now: OffsetDateTime,
) -> Result<SessionUser, AppError> {
    let id = Uuid::now_v7();
    let password_hash = passwords.hash(&input.password).await?;
    let now_ms = i64::try_from(to_unix_ms(now)).map_err(|_| AppError::bad_request(MSG_INVALID))?;
    let skill_level = input.skill_level.map(|s| s.as_str());

    let result = sqlx::query(
        r#"INSERT INTO "User" (
               id, name, phone, "passwordHash", role, "consentAt", "consentVersion", "skillLevel", "createdAt"
           ) VALUES (
               $1::text::uuid,
               $2,
               $3,
               $4,
               'USER'::"Role",
               to_timestamp($5::bigint::double precision / 1000)::timestamptz(3),
               $6,
               $7::"SkillLevel",
               to_timestamp($5::bigint::double precision / 1000)::timestamptz(3)
           )"#,
    )
    .bind(id.to_string())
    .bind(&input.name)
    .bind(&input.phone)
    .bind(password_hash)
    .bind(now_ms)
    .bind(LEGAL_DOCS_VERSION)
    .bind(skill_level)
    .execute(pool)
    .await;

    if let Err(err) = result {
        if is_unique_violation(&err) {
            return Err(AppError::conflict_nestjs(MSG_PHONE_TAKEN));
        }
        return Err(AppError::Db(err));
    }

    Ok(SessionUser {
        id,
        name: input.name.clone(),
        role: Role::User,
        consent_required: false,
    })
}
