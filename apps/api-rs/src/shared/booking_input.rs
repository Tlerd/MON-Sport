use serde_json::{Map, Value};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use super::account::{is_valid_phone, js_trim};
use super::availability::is_valid_nestjs_uuid;
use super::booking_time::{from_unix_ms, is_real_date, to_unix_ms};
use super::messages::{MSG_BOOKING_INVALID, MSG_PAID_INVALID, MSG_PHONE};

const NAME_MAX: usize = 100;
const WEEKS_MIN: f64 = 2.0;
const WEEKS_MAX: f64 = 12.0;
const FIRST_INSTANT_MS: i128 = 946_684_800_000;
const LAST_INSTANT_MS: i128 = 32_503_679_999_999;
const WEEK_MS: i128 = 604_800_000;

type Fail = &'static str;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotRequest {
    pub court_id: Uuid,
    pub start_at: OffsetDateTime,
    pub end_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneBookingRequest {
    pub slot: SlotRequest,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurringRequest {
    pub booking: PhoneBookingRequest,
    pub weeks: u32,
}

fn two_digits(bytes: &[u8], max: u8) -> bool {
    matches!(bytes, [a, b] if a.is_ascii_digit() && b.is_ascii_digit() && (a - b'0') * 10 + (b - b'0') <= max)
}

fn is_offset(zone: &[u8]) -> bool {
    match zone {
        b"Z" => true,
        [b'+' | b'-', h1, h2, b':', m1, m2] => {
            two_digits(&[*h1, *h2], 23) && two_digits(&[*m1, *m2], 59)
        }
        _ => false,
    }
}

pub fn is_iso_datetime(text: &str) -> bool {
    let bytes = text.as_bytes();
    let Some(date) = text.get(..10) else {
        return false;
    };
    if !is_real_date(date) || bytes.len() < 20 {
        return false;
    }
    let clock_ok = bytes[10] == b'T'
        && two_digits(&bytes[11..13], 23)
        && bytes[13] == b':'
        && two_digits(&bytes[14..16], 59)
        && bytes[16] == b':'
        && two_digits(&bytes[17..19], 59);
    let mut zone = &bytes[19..];
    if let Some(fraction) = zone.strip_prefix(b".") {
        let digits = fraction.iter().take_while(|b| b.is_ascii_digit()).count();
        if digits == 0 {
            return false;
        }
        zone = &fraction[digits..];
    }
    clock_ok && is_offset(zone)
}

pub fn parse_instant(text: &str) -> Option<OffsetDateTime> {
    if !is_iso_datetime(text) {
        return None;
    }
    let parsed = OffsetDateTime::parse(text, &Rfc3339).ok()?;
    from_unix_ms(to_unix_ms(parsed))
}

fn instant_field(obj: &Map<String, Value>, key: &str) -> Option<OffsetDateTime> {
    obj.get(key)
        .and_then(Value::as_str)
        .and_then(parse_instant)
        .filter(|at| (FIRST_INSTANT_MS..=LAST_INSTANT_MS).contains(&to_unix_ms(*at)))
}

fn slot(obj: &Map<String, Value>) -> Option<SlotRequest> {
    let court = obj.get("courtId").and_then(Value::as_str)?;
    if !is_valid_nestjs_uuid(court) {
        return None;
    }
    Some(SlotRequest {
        court_id: Uuid::parse_str(court).ok()?,
        start_at: instant_field(obj, "startAt")?,
        end_at: instant_field(obj, "endAt")?,
    })
}

pub fn validate_create_booking(value: &Value) -> Result<SlotRequest, Fail> {
    value.as_object().and_then(slot).ok_or(MSG_BOOKING_INVALID)
}

fn customer_phone(obj: &Map<String, Value>) -> Result<Option<String>, Fail> {
    match obj.get("customerPhone") {
        None => Ok(None),
        Some(Value::String(phone)) if phone.is_empty() => Ok(None),
        Some(Value::String(phone)) if is_valid_phone(phone) => Ok(Some(phone.clone())),
        Some(_) => Err(MSG_PHONE),
    }
}

fn customer_name(obj: &Map<String, Value>) -> Result<Option<String>, Fail> {
    let Some(value) = obj.get("customerName") else {
        return Ok(None);
    };
    let name = js_trim(value.as_str().ok_or(MSG_BOOKING_INVALID)?);
    if name.chars().count() > NAME_MAX {
        return Err(MSG_BOOKING_INVALID);
    }
    Ok((!name.is_empty()).then(|| name.to_owned()))
}

fn phone_booking(obj: &Map<String, Value>, extra: &[&str]) -> Result<PhoneBookingRequest, Fail> {
    let phone = customer_phone(obj)?;
    let known = [
        "courtId",
        "startAt",
        "endAt",
        "customerName",
        "customerPhone",
    ];
    if obj
        .keys()
        .any(|key| !known.contains(&key.as_str()) && !extra.contains(&key.as_str()))
    {
        return Err(MSG_BOOKING_INVALID);
    }
    Ok(PhoneBookingRequest {
        slot: slot(obj).ok_or(MSG_BOOKING_INVALID)?,
        customer_name: customer_name(obj)?,
        customer_phone: phone,
    })
}

pub fn validate_phone_booking(value: &Value) -> Result<PhoneBookingRequest, Fail> {
    phone_booking(value.as_object().ok_or(MSG_BOOKING_INVALID)?, &[])
}

pub fn validate_recurring_booking(value: &Value) -> Result<RecurringRequest, Fail> {
    let obj = value.as_object().ok_or(MSG_BOOKING_INVALID)?;
    let booking = phone_booking(obj, &["weeks"])?;
    let weeks = obj
        .get("weeks")
        .and_then(Value::as_f64)
        .filter(|w| w.fract() == 0.0 && (WEEKS_MIN..=WEEKS_MAX).contains(w))
        .ok_or(MSG_BOOKING_INVALID)?;
    let last_end = to_unix_ms(booking.slot.end_at) + (weeks as i128 - 1) * WEEK_MS;
    if last_end > LAST_INSTANT_MS {
        return Err(MSG_BOOKING_INVALID);
    }
    Ok(RecurringRequest {
        booking,
        weeks: weeks as u32,
    })
}

pub fn validate_paid_at_venue(value: &Value) -> Result<bool, Fail> {
    value
        .get("paidAtVenue")
        .and_then(Value::as_bool)
        .ok_or(MSG_PAID_INVALID)
}
