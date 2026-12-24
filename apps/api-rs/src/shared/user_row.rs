use sqlx::FromRow;

use crate::error::AppError;
use crate::shared::admin_views::{AccountView, StaffView};
use crate::shared::booking::Role;
use crate::shared::convert::{db_uuid, iso_from_ms, iso_from_ms_opt};

pub const USER_COLUMNS: &str = r#"id::text AS id, name, phone, role, (EXTRACT(EPOCH FROM "lockedAt") * 1000)::bigint AS "lockedMs", "deletedAt" IS NOT NULL AS deleted, "staffVenueId"::text AS "staffVenueId", (EXTRACT(EPOCH FROM "createdAt") * 1000)::bigint AS "createdMs""#;

#[derive(Debug, FromRow)]
pub struct UserRow {
    pub id: String,
    pub name: String,
    pub phone: String,
    pub role: Role,
    #[sqlx(rename = "lockedMs")]
    pub locked_ms: Option<i64>,
    pub deleted: bool,
    #[sqlx(rename = "staffVenueId")]
    pub staff_venue_id: Option<String>,
    #[sqlx(rename = "createdMs")]
    pub created_ms: i64,
}

impl UserRow {
    pub fn account_view(&self) -> Result<AccountView, AppError> {
        Ok(AccountView {
            id: db_uuid(&self.id)?,
            name: self.name.clone(),
            phone: self.phone.clone(),
            role: self.role,
            locked_at: iso_from_ms_opt(self.locked_ms)?,
            created_at: iso_from_ms(self.created_ms)?,
        })
    }

    pub fn staff_view(&self) -> Result<StaffView, AppError> {
        let venue_id = self
            .staff_venue_id
            .as_deref()
            .ok_or(AppError::Db(sqlx::Error::RowNotFound))?;
        Ok(StaffView {
            id: db_uuid(&self.id)?,
            name: self.name.clone(),
            phone: self.phone.clone(),
            venue_id: db_uuid(venue_id)?,
            locked_at: iso_from_ms_opt(self.locked_ms)?,
        })
    }
}
