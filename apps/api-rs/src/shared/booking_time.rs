use serde::{Deserialize, Serialize};
use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

use super::booking::BookingStatus;

pub const MINUTE_MS: i128 = 60_000;
pub const SLOT_MS: i128 = 30 * MINUTE_MS;
pub const HOUR_MS: i128 = 60 * MINUTE_MS;
pub const DAY_MS: i128 = 24 * HOUR_MS;
pub const VN_OFFSET_MS: i128 = 7 * HOUR_MS;
pub const USER_CANCEL_WINDOW_MS: i128 = 6 * HOUR_MS;
const PEAK_START: i32 = 17 * 60;
const PEAK_END: i32 = 22 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CancelDecision {
    Allow,
    CallOwner,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VnWeekRange {
    pub week_start: String,
    pub week_end: String,
    pub from: OffsetDateTime,
    pub to: OffsetDateTime,
}

pub fn to_unix_ms(at: OffsetDateTime) -> i128 {
    at.unix_timestamp_nanos().div_euclid(1_000_000)
}

pub fn from_unix_ms(ms: i128) -> Option<OffsetDateTime> {
    OffsetDateTime::from_unix_timestamp_nanos(ms.checked_mul(1_000_000)?).ok()
}

pub fn format_iso_ms(at: OffsetDateTime) -> String {
    let utc = at.to_offset(UtcOffset::UTC);
    let year = utc.year();
    let month = u8::from(utc.month());
    let day = utc.day();
    let hour = utc.hour();
    let minute = utc.minute();
    let second = utc.second();
    let ms = utc.millisecond();
    if year < 0 {
        format!(
            "-{:06}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{ms:03}Z",
            year.unsigned_abs()
        )
    } else {
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{ms:03}Z")
    }
}

pub fn format_ms_iso(ms: i128) -> Option<String> {
    from_unix_ms(ms).map(format_iso_ms)
}

fn format_ymd(date: Date) -> String {
    let year = date.year();
    let month = u8::from(date.month());
    let day = date.day();
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn parse_ymd(ymd: &str) -> Option<Date> {
    let bytes = ymd.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    if !bytes[0..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let year: i32 = ymd[0..4].parse().ok()?;
    let month_num: u8 = ymd[5..7].parse().ok()?;
    let day: u8 = ymd[8..10].parse().ok()?;
    let month = Month::try_from(month_num).ok()?;
    Date::from_calendar_date(year, month, day).ok()
}

pub fn is_real_date(ymd: &str) -> bool {
    parse_ymd(ymd).is_some()
}

pub fn start_of_day_vn(ymd: &str) -> Option<OffsetDateTime> {
    let date = parse_ymd(ymd)?;
    let offset = UtcOffset::from_hms(7, 0, 0).ok()?;
    Some(
        PrimitiveDateTime::new(date, Time::MIDNIGHT)
            .assume_offset(offset)
            .to_offset(UtcOffset::UTC),
    )
}

pub fn minute_of_day_vn(at: OffsetDateTime) -> i32 {
    let vn_ms = to_unix_ms(at) + VN_OFFSET_MS;
    vn_ms.div_euclid(MINUTE_MS).rem_euclid(24 * 60) as i32
}

pub fn is_on_grid(at: OffsetDateTime) -> bool {
    to_unix_ms(at).rem_euclid(SLOT_MS) == 0
}

pub fn is_long_enough(start_at: OffsetDateTime, end_at: OffsetDateTime) -> bool {
    to_unix_ms(end_at) - to_unix_ms(start_at) >= HOUR_MS
}

pub fn booking_price(
    start_at: OffsetDateTime,
    end_at: OffsetDateTime,
    price_normal: i32,
    price_peak: i32,
) -> i64 {
    let mut t = to_unix_ms(start_at);
    let end_ms = to_unix_ms(end_at);
    let mut hourly_sum: i64 = 0;
    while t < end_ms {
        let minute = (t + VN_OFFSET_MS).div_euclid(MINUTE_MS).rem_euclid(24 * 60) as i32;
        if (PEAK_START..PEAK_END).contains(&minute) {
            hourly_sum += i64::from(price_peak);
        } else {
            hourly_sum += i64::from(price_normal);
        }
        t += SLOT_MS;
    }
    (hourly_sum + 1).div_euclid(2)
}

pub fn confirm_deadline(
    requested_at: OffsetDateTime,
    start_at: OffsetDateTime,
) -> Option<OffsetDateTime> {
    let req_bound = to_unix_ms(requested_at) + 2 * HOUR_MS;
    let start_bound = to_unix_ms(start_at) - HOUR_MS;
    from_unix_ms(req_bound.min(start_bound))
}

pub fn user_cancel_decision(
    status: BookingStatus,
    start_at: OffsetDateTime,
    now: OffsetDateTime,
) -> CancelDecision {
    let until_start = to_unix_ms(start_at) - to_unix_ms(now);
    if until_start <= 0 {
        return CancelDecision::None;
    }
    match status {
        BookingStatus::Pending => CancelDecision::Allow,
        BookingStatus::Confirmed => {
            if until_start >= USER_CANCEL_WINDOW_MS {
                CancelDecision::Allow
            } else {
                CancelDecision::CallOwner
            }
        }
        BookingStatus::Rejected | BookingStatus::Expired | BookingStatus::Cancelled => {
            CancelDecision::None
        }
    }
}

pub fn vn_date_string(at: OffsetDateTime) -> Option<String> {
    let shifted = from_unix_ms(to_unix_ms(at) + VN_OFFSET_MS)?.to_offset(UtcOffset::UTC);
    Some(format_ymd(shifted.date()))
}

pub fn add_days_ymd(ymd: &str, days: i64) -> Option<String> {
    let date = parse_ymd(ymd)?;
    let shifted = date.checked_add(Duration::days(days))?;
    Some(format_ymd(shifted))
}

pub fn vn_week_range(ymd: &str) -> Option<VnWeekRange> {
    let date = parse_ymd(ymd)?;
    let days_from_monday = i64::from(date.weekday().number_days_from_monday());
    let monday = date.checked_sub(Duration::days(days_from_monday))?;
    let sunday = monday.checked_add(Duration::days(6))?;
    let next_monday = monday.checked_add(Duration::days(7))?;
    let week_start = format_ymd(monday);
    let week_end = format_ymd(sunday);
    let from = start_of_day_vn(&week_start)?;
    let to = start_of_day_vn(&format_ymd(next_monday))?;
    Some(VnWeekRange {
        week_start,
        week_end,
        from,
        to,
    })
}

pub fn round_fixed_4(value: f64) -> f64 {
    if (value * 32.0).rem_euclid(2.0) == 1.0 {
        return (value * 10_000.0).ceil() / 10_000.0;
    }
    format!("{value:.4}").parse().unwrap_or(value)
}

pub fn vn_month_days(year: i32, month: Month) -> Option<u8> {
    let (next_year, next_month) = if month == Month::December {
        (year.checked_add(1)?, Month::January)
    } else {
        (year, month.next())
    };
    let first_of_next = Date::from_calendar_date(next_year, next_month, 1).ok()?;
    Some(first_of_next.previous_day()?.day())
}
