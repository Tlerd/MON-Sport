use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::booking::{BookingSource, BookingStatus, Sport};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "MatchStatus", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MatchStatus {
    Open,
    Full,
    Cancelled,
    Finished,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MatchSummary {
    pub id: Uuid,
    pub status: MatchStatus,
    #[schema(minimum = 2, maximum = 30)]
    pub capacity: i32,
    #[schema(minimum = 0)]
    pub joined_count: i32,
    #[schema(minimum = 0)]
    pub price_per_slot: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookingView {
    pub id: Uuid,
    pub court_id: Uuid,
    #[schema(required = false)]
    pub series_id: Option<Uuid>,
    pub start_at: String,
    pub end_at: String,
    pub status: BookingStatus,
    pub source: BookingSource,
    #[schema(minimum = 0)]
    pub price_total: i32,
    #[schema(required = true)]
    pub confirm_deadline: Option<String>,
    #[schema(required = true)]
    pub confirmed_at: Option<String>,
    #[schema(required = true)]
    pub cancelled_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyBookingView {
    #[serde(flatten)]
    pub booking: BookingView,
    pub court_name: String,
    pub venue_name: String,
    pub venue_phone: String,
    pub sport: Sport,
    #[schema(required = true)]
    pub r#match: Option<MatchSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BookingCustomer {
    pub name: String,
    #[schema(required = true)]
    pub phone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OwnerBookingView {
    #[serde(flatten)]
    pub booking: BookingView,
    #[schema(required = true)]
    pub paid_at_venue: bool,
    #[schema(inline)]
    pub customer: BookingCustomer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SkippedSlot {
    pub start_at: String,
    pub end_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecurringPhoneBookingResponse {
    pub series_id: Uuid,
    pub created: Vec<OwnerBookingView>,
    #[schema(inline)]
    pub skipped: Vec<SkippedSlot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaidAtVenueResponse {
    pub id: String,
    pub paid_at_venue: bool,
}
