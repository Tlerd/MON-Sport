use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::booking_time::{
    HOUR_MS, MINUTE_MS, SLOT_MS, format_ms_iso, is_real_date, start_of_day_vn, to_unix_ms,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusyRange {
    pub start_at: OffsetDateTime,
    pub end_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FreeRange {
    #[schema(format = DateTime)]
    pub start_at: String,
    #[schema(format = DateTime)]
    pub end_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Availability {
    pub court_id: Uuid,
    #[schema(format = Date)]
    pub date: String,
    #[schema(minimum = 0, maximum = 1410)]
    pub opens_at: i32,
    #[schema(minimum = 30, maximum = 1440)]
    pub closes_at: i32,
    pub free: Vec<FreeRange>,
}

pub fn is_valid_nestjs_uuid(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (idx, &b) in bytes.iter().enumerate() {
        if matches!(idx, 8 | 13 | 18 | 23) {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    let hex_only_eq = |target: u8| {
        bytes
            .iter()
            .enumerate()
            .filter(|&(idx, _)| !matches!(idx, 8 | 13 | 18 | 23))
            .all(|(_, &b)| b.to_ascii_lowercase() == target)
    };
    if hex_only_eq(b'0') || hex_only_eq(b'f') {
        return true;
    }
    let version = bytes[14];
    let variant = bytes[19].to_ascii_lowercase();
    (b'1'..=b'8').contains(&version) && matches!(variant, b'8' | b'9' | b'a' | b'b')
}

pub fn parse_availability_query(pairs: &[(String, String)]) -> Option<String> {
    if pairs.len() != 1 || pairs[0].0 != "date" || !is_real_date(&pairs[0].1) {
        return None;
    }
    Some(pairs[0].1.clone())
}

pub fn free_ranges(
    date: &str,
    opens_at: i32,
    closes_at: i32,
    now: OffsetDateTime,
    busy: &[BusyRange],
) -> Option<Vec<FreeRange>> {
    let day_start = to_unix_ms(start_of_day_vn(date)?);
    let window_end = day_start + i128::from(closes_at) * MINUTE_MS;
    let earliest = (to_unix_ms(now).div_euclid(SLOT_MS) + 1) * SLOT_MS;
    let mut cursor = (day_start + i128::from(opens_at) * MINUTE_MS).max(earliest);
    let mut sorted: Vec<(i128, i128)> = busy
        .iter()
        .map(|b| (to_unix_ms(b.start_at), to_unix_ms(b.end_at)))
        .collect();
    sorted.sort_by_key(|&(start, _)| start);

    let mut free = Vec::new();
    for (start_ms, end_ms) in sorted {
        if cursor >= window_end {
            break;
        }
        if start_ms > cursor {
            let to = start_ms.min(window_end);
            if to - cursor >= HOUR_MS {
                free.push(FreeRange {
                    start_at: format_ms_iso(cursor)?,
                    end_at: format_ms_iso(to)?,
                });
            }
        }
        cursor = cursor.max(end_ms);
    }
    if cursor < window_end && window_end - cursor >= HOUR_MS {
        free.push(FreeRange {
            start_at: format_ms_iso(cursor)?,
            end_at: format_ms_iso(window_end)?,
        });
    }
    Some(free)
}
