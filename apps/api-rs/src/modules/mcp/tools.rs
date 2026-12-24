use serde::Serialize;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::throttle::{ThrottleCounter, ThrottleService};
use crate::modules::bookings::{cancel, service as bookings};
use crate::modules::matches::{lifecycle, moves, service as matches};
use crate::modules::venues::{availability_service, venues_service};
use crate::shared::access_token::AccessTokenScope;
use crate::shared::booking::Role;
use crate::shared::booking_input::{SlotRequest, parse_instant};

use super::input::{self, Call};
use super::protocol::RpcError;

const TOOLS: &str = include_str!("tools.json");
const TOO_MANY: &str = "Quá nhiều lệnh. Thử lại sau";
const GENERIC: &str = "Có lỗi xảy ra. Thử lại sau";
const MAYBE_RAN: &str = "Lệnh có thể đã chạy. Xem list_my_bookings trước khi thử lại";

pub struct Caller {
    pub user_id: Uuid,
    pub role: Role,
    pub scope: AccessTokenScope,
}

enum Failure {
    App(AppError),
    MaybeRan,
}

impl From<AppError> for Failure {
    fn from(error: AppError) -> Self {
        Self::App(error)
    }
}

fn is_write(tool: &Value) -> bool {
    tool["annotations"]["readOnlyHint"] == false
}

pub fn list(scope: AccessTokenScope) -> Result<Vec<Value>, RpcError> {
    let mut tools: Vec<Value> = serde_json::from_str(TOOLS)?;
    if matches!(scope, AccessTokenScope::Read) {
        tools.retain(|tool| !is_write(tool));
    }
    Ok(tools)
}

fn failure(text: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "isError": true })
}

fn success<T: Serialize>(output: &T) -> Result<Value, Failure> {
    let encode = |_| Failure::App(AppError::Db(sqlx::Error::Protocol("encode".to_owned())));
    let text = serde_json::to_string(output).map_err(encode)?;
    let structured = serde_json::to_value(output).map_err(encode)?;
    Ok(json!({ "content": [{ "type": "text", "text": text }], "structuredContent": structured }))
}

fn error_text(error: &AppError) -> String {
    match error {
        AppError::Http { status, body } if !status.is_server_error() => {
            body["message"].as_str().unwrap_or(GENERIC).to_owned()
        }
        AppError::TooManyRequests { message, .. } => (*message).to_owned(),
        _ => GENERIC.to_owned(),
    }
}

async fn allowed(state: &AppState, user_id: Uuid, write: bool) -> Result<bool, AppError> {
    let throttle =
        ThrottleService::new(&state.db, state.clock.as_ref(), &state.auth.session_secret);
    let user = user_id.to_string();
    let calls = throttle.hit(ThrottleCounter::McpCall, &user).await?;
    let writes = if write {
        throttle.hit(ThrottleCounter::McpWrite, &user).await?
    } else {
        None
    };
    throttle.cleanup_old().await?;
    Ok(calls.is_none() && writes.is_none())
}

pub async fn call(
    state: &AppState,
    caller: &Caller,
    name: &str,
    args: &Map<String, Value>,
) -> Option<Value> {
    let tool = list(caller.scope)
        .ok()?
        .into_iter()
        .find(|tool| tool["name"] == name)?;
    let parsed = match input::parse(name, args)? {
        Ok(parsed) => parsed,
        Err(issues) => {
            return Some(failure(&format!(
                "Input validation error: Invalid arguments for tool {name}: {issues}"
            )));
        }
    };
    match allowed(state, caller.user_id, is_write(&tool)).await {
        Ok(true) => {}
        Ok(false) => return Some(failure(TOO_MANY)),
        Err(_) => return Some(failure(GENERIC)),
    }
    Some(match run(state, caller.user_id, parsed).await {
        Ok(result) => result,
        Err(Failure::App(error)) => failure(&error_text(&error)),
        Err(Failure::MaybeRan) => failure(MAYBE_RAN),
    })
}

async fn run(state: &AppState, user: Uuid, call: Call) -> Result<Value, Failure> {
    match call {
        Call::Search { sport, name } => {
            let found =
                venues_service::search_venues(&state.db, sport.as_deref(), name.as_deref()).await?;
            success(&Venues { venues: found })
        }
        Call::Availability { court_id, date } => success(
            &availability_service::get_availability(
                &state.db,
                state.clock.as_ref(),
                court_id,
                &date,
            )
            .await?,
        ),
        Call::Request(slot) => request_booking(state, user, &slot).await,
        Call::MyBookings => success(&Bookings {
            bookings: bookings::mine(state, user).await?,
        }),
        Call::Cancel(id) => success(&Booking {
            booking: cancel::cancel_own(state, user, id).await?,
        }),
        Call::Matches(query) => success(&Matches {
            matches: matches::list(state, &query).await?,
        }),
        Call::Open(new) => success(&Match {
            found: lifecycle::create(state, user, &new).await?,
        }),
        Call::Join(id) => success(&Match {
            found: moves::join(state, user, id).await?,
        }),
        Call::Leave(id) => success(&Match {
            found: moves::leave(state, user, id).await?,
        }),
    }
}

#[derive(Serialize)]
struct Venues<T> {
    venues: T,
}

#[derive(Serialize)]
struct Bookings<T> {
    bookings: T,
}

#[derive(Serialize)]
struct Booking<T> {
    booking: T,
}

#[derive(Serialize)]
struct Matches<T> {
    matches: T,
}

#[derive(Serialize)]
struct Match<T> {
    #[serde(rename = "match")]
    found: T,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Requested<T> {
    booking: T,
    venue_name: String,
    court_name: String,
    venue_phone: String,
    message: String,
}

fn until(deadline: Option<&str>) -> String {
    let local = deadline
        .and_then(parse_instant)
        .zip(time::UtcOffset::from_hms(7, 0, 0).ok())
        .map(|(at, offset)| at.to_offset(offset));
    local.map_or_else(String::new, |at| {
        format!(
            " Hạn xác nhận: {:02}:{:02} {:02}/{:02} (giờ Việt Nam).",
            at.hour(),
            at.minute(),
            at.day(),
            u8::from(at.month())
        )
    })
}

async fn request_booking(
    state: &AppState,
    user: Uuid,
    slot: &SlotRequest,
) -> Result<Value, Failure> {
    let booking = bookings::request(state, user, slot).await?;
    let court: Option<(String, String, String)> = sqlx::query_as(
        r#"SELECT c.name, v.name, v.phone FROM "Court" c JOIN "Venue" v ON v.id = c."venueId" WHERE c.id = $1::text::uuid"#,
    )
    .bind(slot.court_id.to_string())
    .fetch_optional(&state.db)
    .await
    .map_err(|_| Failure::MaybeRan)?;
    let (court_name, venue_name, venue_phone) = court.ok_or(Failure::MaybeRan)?;
    let message = format!(
        "Yêu cầu đang chờ chủ sân xác nhận.{} Gọi chủ sân: {venue_phone}",
        until(booking.confirm_deadline.as_deref())
    );
    success(&Requested {
        booking,
        venue_name,
        court_name,
        venue_phone,
        message,
    })
}
