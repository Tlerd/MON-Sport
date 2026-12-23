use serde::{Serialize, Serializer};
use utoipa::ToSchema;
use uuid::Uuid;

use super::booking::{CourtView, Role};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StaffView {
    pub id: Uuid,
    pub name: String,
    pub phone: String,
    pub venue_id: Uuid,
    #[schema(required = true)]
    pub locked_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub id: Uuid,
    pub name: String,
    pub phone: String,
    pub role: Role,
    #[schema(required = true)]
    pub locked_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct OwnerInfo {
    pub id: Uuid,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdminVenueView {
    pub id: Uuid,
    pub name: String,
    pub address: String,
    pub phone: String,
    pub opens_at: i32,
    pub closes_at: i32,
    pub courts: Vec<CourtView>,
    #[schema(inline)]
    pub owner: OwnerInfo,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "UPPERCASE")]
pub struct Accounts {
    pub admin: i64,
    pub owner: i64,
    pub user: i64,
    pub staff: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = AdminVenueStat)]
pub struct VenueStat {
    pub venue_id: Uuid,
    pub venue_name: String,
    pub booking_count: i64,
    pub match_count: i64,
}

pub fn js_number<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    if value.fract() == 0.0 && value.abs() < 9.0e15 {
        serializer.serialize_i64(*value as i64)
    } else {
        serializer.serialize_f64(*value)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdminStatsView {
    pub date: String,
    pub week_start: String,
    pub week_end: String,
    #[schema(inline)]
    pub accounts: Accounts,
    pub new_users: i64,
    pub active_users: i64,
    #[schema(required = true)]
    pub avg_confirm_minutes: Option<i64>,
    #[serde(serialize_with = "js_number")]
    pub expiry_rate: f64,
    pub venues: Vec<VenueStat>,
}
