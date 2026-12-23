use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, UtcOffset};
use utoipa::ToSchema;
use uuid::Uuid;

use super::booking_time::{VN_OFFSET_MS, from_unix_ms, to_unix_ms};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "NotificationType", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NotificationType {
    BookingRequested,
    BookingConfirmed,
    BookingRejected,
    MatchCancelled,
    MatchJoinRequested,
    MatchJoinApproved,
    MatchJoinRejected,
}

impl NotificationType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BookingRequested => "BOOKING_REQUESTED",
            Self::BookingConfirmed => "BOOKING_CONFIRMED",
            Self::BookingRejected => "BOOKING_REJECTED",
            Self::MatchCancelled => "MATCH_CANCELLED",
            Self::MatchJoinRequested => "MATCH_JOIN_REQUESTED",
            Self::MatchJoinApproved => "MATCH_JOIN_APPROVED",
            Self::MatchJoinRejected => "MATCH_JOIN_REJECTED",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NotificationItemView {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: NotificationType,
    pub booking_id: Uuid,
    #[schema(required = true)]
    pub match_id: Option<Uuid>,
    #[schema(required = true)]
    pub read_at: Option<String>,
    pub created_at: String,
    pub title: String,
    pub message: String,
    pub venue_name: String,
    pub court_name: String,
    pub start_at: String,
    pub end_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NotificationsListResponse {
    pub unread_count: i64,
    pub items: Vec<NotificationItemView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NotificationReadResponse {
    pub id: Uuid,
    pub read_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NotificationReadAllResponse {
    pub count: i64,
}

pub fn format_slot_time(start: OffsetDateTime, end: OffsetDateTime) -> Option<String> {
    let start_vn = from_unix_ms(to_unix_ms(start) + VN_OFFSET_MS)?.to_offset(UtcOffset::UTC);
    let end_vn = from_unix_ms(to_unix_ms(end) + VN_OFFSET_MS)?.to_offset(UtcOffset::UTC);
    let sh = start_vn.hour();
    let sm = start_vn.minute();
    let eh = end_vn.hour();
    let em = end_vn.minute();
    let day = start_vn.day();
    let month = u8::from(start_vn.month());
    let year = start_vn.year();
    Some(format!(
        "{sh:02}:{sm:02} - {eh:02}:{em:02} ngày {day:02}/{month:02}/{year:04}"
    ))
}

pub fn format_notification_content(
    kind: NotificationType,
    venue_name: &str,
    court_name: &str,
    start_at: OffsetDateTime,
    end_at: OffsetDateTime,
) -> Option<(String, String)> {
    let slot_time = format_slot_time(start_at, end_at)?;
    let (title, message) = match kind {
        NotificationType::BookingRequested => (
            "Yêu cầu đặt sân mới",
            format!("Có yêu cầu đặt sân tại {venue_name} - {court_name} khung {slot_time}."),
        ),
        NotificationType::BookingConfirmed => (
            "Yêu cầu đặt sân đã được xác nhận",
            format!(
                "Chủ sân đã xác nhận yêu cầu đặt sân tại {venue_name} - {court_name} khung {slot_time}."
            ),
        ),
        NotificationType::BookingRejected => (
            "Yêu cầu đặt sân bị từ chối",
            format!(
                "Chủ sân đã từ chối yêu cầu đặt sân tại {venue_name} - {court_name} khung {slot_time}."
            ),
        ),
        NotificationType::MatchCancelled => (
            "Trận đấu đã bị hủy",
            format!("Trận đấu tại {venue_name} - {court_name} khung {slot_time} đã bị hủy."),
        ),
        NotificationType::MatchJoinRequested => (
            "Có người xin vào trận",
            format!(
                "Có người xin vào trận của bạn tại {venue_name} - {court_name} khung {slot_time}."
            ),
        ),
        NotificationType::MatchJoinApproved => (
            "Bạn đã được vào trận",
            format!(
                "Host đã duyệt yêu cầu vào trận tại {venue_name} - {court_name} khung {slot_time}."
            ),
        ),
        NotificationType::MatchJoinRejected => (
            "Yêu cầu vào trận bị từ chối",
            format!(
                "Host đã từ chối yêu cầu vào trận tại {venue_name} - {court_name} khung {slot_time}."
            ),
        ),
    };
    Some((title.to_owned(), message))
}
