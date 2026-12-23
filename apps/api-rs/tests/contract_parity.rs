use std::error::Error;

use monsport_api::config::DEV_SESSION_SECRET;
use monsport_api::modules::auth::session::issue_session;
use monsport_api::shared::account::{
    RegisterRequest, SkillLevel, validate_consent, validate_login, validate_register,
};
use monsport_api::shared::availability::{BusyRange, FreeRange, free_ranges};
use monsport_api::shared::booking::BookingStatus;
use monsport_api::shared::booking_time::{
    CancelDecision, add_days_ymd, booking_price, confirm_deadline, format_iso_ms, is_long_enough,
    is_on_grid, is_real_date, minute_of_day_vn, start_of_day_vn, to_unix_ms, user_cancel_decision,
    vn_date_string, vn_week_range,
};
use monsport_api::shared::common_passwords::is_weak_password;
use monsport_api::shared::messages::{LEGAL_DOCS_VERSION, MSG_CONSENT, MSG_LOGIN_INVALID};
use monsport_api::shared::notification::{NotificationType, format_notification_content};
use monsport_api::shared::openapi::ApiDoc;
use serde::Deserialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use utoipa::OpenApi;

const VECTORS_JSON: &str = include_str!("../../../harness/contract-parity/vectors.json");
const SCHEMAS_JSON: &str = include_str!("../../../harness/contract-parity/rust-schemas.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vectors {
    free_ranges: Vec<FreeRangesCase>,
    #[serde(rename = "startOfDayVN")]
    start_of_day_vn: Vec<StartOfDayCase>,
    #[serde(rename = "minuteOfDayVN")]
    minute_of_day_vn: Vec<MinuteOfDayCase>,
    is_on_grid: Vec<BoolAtCase>,
    is_long_enough: Vec<LongEnoughCase>,
    booking_price: Vec<BookingPriceCase>,
    confirm_deadline: Vec<ConfirmDeadlineCase>,
    user_cancel_decision: Vec<CancelDecisionCase>,
    vn_date_string: Vec<VnDateCase>,
    is_real_date: Vec<IsRealDateCase>,
    add_days_ymd: Vec<AddDaysCase>,
    vn_week_range: Vec<VnWeekCase>,
    legal_docs_version: String,
    is_weak_password: Vec<WeakPasswordCase>,
    register_request: Vec<RegisterCase>,
    login_request: Vec<LoginCase>,
    consent_input: Vec<ConsentCase>,
    session_cookie: SessionCookieCase,
    notification_content: Vec<NotificationContentCase>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NotificationContentCase {
    #[serde(rename = "type")]
    kind: NotificationType,
    venue_name: String,
    court_name: String,
    start_at: String,
    end_at: String,
    title: String,
    message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionCookieCase {
    user_id: String,
    now: String,
    expected: String,
}

#[derive(Deserialize)]
struct WeakPasswordCase {
    password: String,
    phone: String,
    expected: bool,
}

#[derive(Deserialize)]
struct RegisterCase {
    name: String,
    input: serde_json::Value,
    expected: RegisterExpected,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RegisterExpected {
    Ok { ok: bool, data: RegisterData },
    Err { ok: bool, message: String },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegisterData {
    name: String,
    phone: String,
    password: String,
    skill_level: Option<SkillLevel>,
    consent: bool,
}

#[derive(Deserialize)]
struct LoginCase {
    name: String,
    input: serde_json::Value,
    expected: SimpleExpected,
}

#[derive(Deserialize)]
struct ConsentCase {
    name: String,
    input: serde_json::Value,
    expected: SimpleExpected,
}

#[derive(Deserialize)]
struct SimpleExpected {
    ok: bool,
    message: Option<String>,
}

#[derive(Deserialize)]
struct FreeRangesCase {
    name: String,
    input: FreeRangesInput,
    expected: Vec<FreeRange>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FreeRangesInput {
    date: String,
    opens_at: i32,
    closes_at: i32,
    now: String,
    busy: Vec<BusyInput>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BusyInput {
    start_at: String,
    end_at: String,
}

#[derive(Deserialize)]
struct StartOfDayCase {
    date: String,
    expected: String,
}

#[derive(Deserialize)]
struct MinuteOfDayCase {
    at: String,
    expected: i32,
}

#[derive(Deserialize)]
struct BoolAtCase {
    at: String,
    expected: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LongEnoughCase {
    start_at: String,
    end_at: String,
    expected: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BookingPriceCase {
    start_at: String,
    end_at: String,
    price_normal: i32,
    price_peak: i32,
    expected: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConfirmDeadlineCase {
    requested_at: String,
    start_at: String,
    expected: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CancelDecisionCase {
    status: BookingStatus,
    start_at: String,
    now: String,
    expected: CancelDecision,
}

#[derive(Deserialize)]
struct VnDateCase {
    at: String,
    expected: String,
}

#[derive(Deserialize)]
struct IsRealDateCase {
    ymd: String,
    expected: bool,
}

#[derive(Deserialize)]
struct AddDaysCase {
    ymd: String,
    days: i64,
    expected: String,
}

#[derive(Deserialize)]
struct VnWeekCase {
    ymd: String,
    expected: VnWeekExpected,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VnWeekExpected {
    week_start: String,
    week_end: String,
    from: String,
    to: String,
}

fn parse_dt(s: &str) -> Result<OffsetDateTime, Box<dyn Error>> {
    Ok(OffsetDateTime::parse(s, &Rfc3339)?)
}

#[test]
fn golden_vectors_match_rust_shared() -> Result<(), Box<dyn Error>> {
    let vectors: Vectors = serde_json::from_str(VECTORS_JSON)?;

    for item in &vectors.free_ranges {
        let now = parse_dt(&item.input.now)?;
        let mut busy = Vec::with_capacity(item.input.busy.len());
        for b in &item.input.busy {
            busy.push(BusyRange {
                start_at: parse_dt(&b.start_at)?,
                end_at: parse_dt(&b.end_at)?,
            });
        }
        let actual = free_ranges(
            &item.input.date,
            item.input.opens_at,
            item.input.closes_at,
            now,
            &busy,
        )
        .ok_or_else(|| format!("free_ranges returned None for {}", item.name))?;
        assert_eq!(actual, item.expected, "freeRanges case: {}", item.name);
    }

    for item in &vectors.start_of_day_vn {
        let dt = start_of_day_vn(&item.date)
            .ok_or_else(|| format!("start_of_day_vn None for {}", item.date))?;
        assert_eq!(
            format_iso_ms(dt),
            item.expected,
            "startOfDayVN {}",
            item.date
        );
    }

    for item in &vectors.minute_of_day_vn {
        assert_eq!(minute_of_day_vn(parse_dt(&item.at)?), item.expected);
    }

    for item in &vectors.is_on_grid {
        assert_eq!(is_on_grid(parse_dt(&item.at)?), item.expected);
    }

    for item in &vectors.is_long_enough {
        assert_eq!(
            is_long_enough(parse_dt(&item.start_at)?, parse_dt(&item.end_at)?),
            item.expected
        );
    }

    for item in &vectors.booking_price {
        assert_eq!(
            booking_price(
                parse_dt(&item.start_at)?,
                parse_dt(&item.end_at)?,
                item.price_normal,
                item.price_peak,
            ),
            item.expected
        );
    }

    for item in &vectors.confirm_deadline {
        let dl = confirm_deadline(parse_dt(&item.requested_at)?, parse_dt(&item.start_at)?)
            .ok_or("confirm_deadline None")?;
        assert_eq!(format_iso_ms(dl), item.expected);
    }

    for item in &vectors.user_cancel_decision {
        assert_eq!(
            user_cancel_decision(item.status, parse_dt(&item.start_at)?, parse_dt(&item.now)?),
            item.expected
        );
    }

    for item in &vectors.vn_date_string {
        let s = vn_date_string(parse_dt(&item.at)?).ok_or("vn_date_string None")?;
        assert_eq!(s, item.expected);
    }

    for item in &vectors.is_real_date {
        assert_eq!(
            is_real_date(&item.ymd),
            item.expected,
            "isRealDate {}",
            item.ymd
        );
    }

    for item in &vectors.add_days_ymd {
        let s = add_days_ymd(&item.ymd, item.days).ok_or("add_days_ymd None")?;
        assert_eq!(s, item.expected);
    }

    for item in &vectors.vn_week_range {
        let r = vn_week_range(&item.ymd).ok_or("vn_week_range None")?;
        assert_eq!(r.week_start, item.expected.week_start);
        assert_eq!(r.week_end, item.expected.week_end);
        assert_eq!(format_iso_ms(r.from), item.expected.from);
        assert_eq!(format_iso_ms(r.to), item.expected.to);
    }

    assert_eq!(LEGAL_DOCS_VERSION, vectors.legal_docs_version);

    for item in &vectors.is_weak_password {
        assert_eq!(
            is_weak_password(&item.password, &item.phone),
            item.expected,
            "isWeakPassword {}",
            item.password
        );
    }

    for item in &vectors.register_request {
        let actual = validate_register(&item.input);
        match &item.expected {
            RegisterExpected::Ok { ok, data } => {
                assert!(*ok);
                let parsed = actual.map_err(|e| format!("{}: unexpected err {e}", item.name))?;
                assert_eq!(
                    parsed,
                    RegisterRequest {
                        name: data.name.clone(),
                        phone: data.phone.clone(),
                        password: data.password.clone(),
                        skill_level: data.skill_level,
                        consent: data.consent,
                    },
                    "register {}",
                    item.name
                );
            }
            RegisterExpected::Err { ok, message } => {
                assert!(!*ok);
                let err = actual
                    .err()
                    .ok_or_else(|| format!("{}: expected err", item.name))?;
                assert_eq!(err, message, "register {}", item.name);
            }
        }
    }

    for item in &vectors.login_request {
        let actual = validate_login(&item.input);
        if item.expected.ok {
            assert!(actual.is_ok(), "login {}", item.name);
        } else {
            let err = actual
                .err()
                .ok_or_else(|| format!("{}: expected err", item.name))?;
            assert_eq!(err, MSG_LOGIN_INVALID, "login {}", item.name);
            assert_eq!(item.expected.message.as_deref(), Some(MSG_LOGIN_INVALID));
        }
    }

    for item in &vectors.consent_input {
        let actual = validate_consent(&item.input);
        if item.expected.ok {
            assert!(actual.is_ok(), "consent {}", item.name);
        } else {
            let err = actual
                .err()
                .ok_or_else(|| format!("{}: expected err", item.name))?;
            assert_eq!(err, MSG_CONSENT, "consent {}", item.name);
            assert_eq!(item.expected.message.as_deref(), Some(MSG_CONSENT));
        }
    }

    let session_now_ms = i64::try_from(to_unix_ms(parse_dt(&vectors.session_cookie.now)?))?;
    let actual_session = issue_session(
        DEV_SESSION_SECRET,
        &vectors.session_cookie.user_id,
        session_now_ms,
    )
    .ok_or("issue_session None")?;
    assert_eq!(
        actual_session, vectors.session_cookie.expected,
        "sessionCookie actual={actual_session}"
    );

    for item in &vectors.notification_content {
        let (title, message) = format_notification_content(
            item.kind,
            &item.venue_name,
            &item.court_name,
            parse_dt(&item.start_at)?,
            parse_dt(&item.end_at)?,
        )
        .ok_or("format_notification_content None")?;
        assert_eq!(title, item.title, "notification title");
        assert_eq!(message, item.message, "notification message");
    }

    Ok(())
}

#[test]
fn openapi_schemas_match_committed_json() -> Result<(), Box<dyn Error>> {
    let doc = serde_json::to_value(ApiDoc::openapi())?;
    let actual = doc
        .get("components")
        .and_then(|c| c.get("schemas"))
        .ok_or("missing components.schemas")?;
    let expected: serde_json::Value = serde_json::from_str(SCHEMAS_JSON)?;
    assert_eq!(actual, &expected);
    Ok(())
}
