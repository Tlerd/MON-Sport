use serde::{Deserialize, Serialize, Serializer};
use utoipa::ToSchema;
use uuid::Uuid;

use super::account::SkillLevel;
use super::booking::{BookingStatus, Sport};
use super::booking_views::MatchStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "JoinMode", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JoinMode {
    Instant,
    Approval,
}

impl JoinMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Instant => "INSTANT",
            Self::Approval => "APPROVAL",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MatchViewerRole {
    Host,
    Player,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequestState {
    Pending,
    Rejected,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchView {
    pub id: Uuid,
    pub booking_id: Uuid,
    pub host_id: Uuid,
    pub host_name: String,
    pub sport: Sport,
    #[schema(minimum = 2, maximum = 30)]
    pub capacity: i32,
    #[schema(minimum = 0)]
    pub joined_count: i32,
    #[schema(minimum = 0)]
    pub price_per_slot: i32,
    pub status: MatchStatus,
    pub booking_status: BookingStatus,
    pub start_at: String,
    pub end_at: String,
    pub court_name: String,
    pub venue_name: String,
    pub venue_address: String,
    pub created_at: String,
    #[schema(required = false)]
    pub join_mode: JoinMode,
    #[schema(required = false)]
    pub host_skill_level: Option<SkillLevel>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayerView {
    pub user_id: Uuid,
    pub name: String,
    #[schema(required = true)]
    pub phone: Option<String>,
    pub joined_at: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailView {
    #[serde(flatten)]
    pub base: MatchView,
    pub players: Vec<MatchPlayerView>,
    pub viewer_role: MatchViewerRole,
    #[schema(required = false, inline)]
    pub my_request: Option<RequestState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(required = false, value_type = i64, minimum = 0)]
    pub pending_count: Option<i64>,
}

fn whole_as_integer<S: Serializer>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
    match value {
        Some(n) if n.fract() == 0.0 => serializer.serialize_i64(*n as i64),
        Some(n) => serializer.serialize_f64(*n),
        None => serializer.serialize_none(),
    }
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlayerReputation {
    #[serde(serialize_with = "whole_as_integer")]
    #[schema(required = true)]
    pub rating_avg: Option<f64>,
    #[schema(minimum = 0)]
    pub rating_count: i32,
    #[schema(minimum = 0)]
    pub no_show_count: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchRequestView {
    pub user_id: Uuid,
    pub name: String,
    pub phone: String,
    pub requested_at: String,
    #[schema(required = false)]
    pub reputation: PlayerReputation,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRatingView {
    pub user_id: Uuid,
    pub name: String,
    #[schema(required = true, minimum = 1, maximum = 5)]
    pub stars: Option<i32>,
    #[schema(required = true)]
    pub no_show: Option<bool>,
}
