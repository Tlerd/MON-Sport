use serde::Serialize;
use uuid::Uuid;

use crate::modules::auth::AuthEventKind;
use crate::shared::account::SkillLevel;
use crate::shared::booking::{BookingSource, BookingStatus, Role, Sport};
use crate::shared::booking_views::MatchStatus;
use crate::shared::match_views::JoinMode;
use crate::shared::notification::NotificationType;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProfile {
    pub id: Uuid,
    pub name: String,
    pub phone: String,
    pub role: Role,
    pub google_sub: Option<String>,
    pub email: Option<String>,
    pub phone_verified_at: Option<String>,
    pub locked_at: Option<String>,
    pub deleted_at: Option<String>,
    pub consent_at: Option<String>,
    pub consent_version: Option<String>,
    pub skill_level: Option<SkillLevel>,
    pub sessions_valid_from: Option<String>,
    pub staff_venue_id: Option<Uuid>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportBooking {
    pub id: Uuid,
    pub court_id: Uuid,
    pub series_id: Option<Uuid>,
    pub start_at: String,
    pub end_at: String,
    pub status: BookingStatus,
    pub source: BookingSource,
    pub created_by_id: Uuid,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub price_total: i32,
    pub paid_at_venue: bool,
    pub confirm_deadline: Option<String>,
    pub confirmed_at: Option<String>,
    pub cancelled_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMatch {
    pub id: Uuid,
    pub booking_id: Uuid,
    pub host_id: Uuid,
    pub sport: Sport,
    pub capacity: i32,
    pub price_per_slot: i32,
    pub status: MatchStatus,
    pub joined_count: i32,
    pub join_mode: JoinMode,
    pub created_at: String,
    pub player_status: Option<String>,
    pub joined_at: Option<String>,
    pub left_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRating {
    pub match_id: Uuid,
    pub rater_id: Uuid,
    pub player_id: Uuid,
    pub stars: Option<i32>,
    pub no_show: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportNotification {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(rename = "type")]
    pub kind: NotificationType,
    pub booking_id: Uuid,
    pub match_id: Option<Uuid>,
    pub read_at: Option<String>,
    pub pushed_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAuthEvent {
    pub id: Uuid,
    pub user_id: Uuid,
    pub kind: AuthEventKind,
    pub at: String,
    pub ip: String,
    pub source_port: Option<i32>,
}
