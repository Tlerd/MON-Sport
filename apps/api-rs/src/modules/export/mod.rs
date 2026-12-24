mod activity_queries;
mod types;
mod user_queries;

use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::convert::{instant_ms, iso_from_ms};

pub use types::{
    ExportAuthEvent, ExportBooking, ExportMatch, ExportNotification, ExportProfile, ExportRating,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportUserArgs {
    pub id: Uuid,
    pub requester: String,
    pub basis: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserExport {
    pub request_id: Uuid,
    pub exported_at: String,
    pub requester: String,
    pub basis: String,
    pub profile: ExportProfile,
    pub bookings: Vec<ExportBooking>,
    pub matches: Vec<ExportMatch>,
    pub ratings: Vec<ExportRating>,
    pub notifications: Vec<ExportNotification>,
    pub auth_events: Vec<ExportAuthEvent>,
}

pub fn parse_export_args<I>(args: I) -> Result<ExportUserArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();
    let mut id: Option<String> = None;
    let mut requester: Option<String> = None;
    let mut basis: Option<String> = None;

    while let Some(arg) = iter.next() {
        let (flag, value) = match arg.split_once('=') {
            Some((flag, val)) => (flag.to_owned(), val.to_owned()),
            None => {
                let Some(val) = iter.next() else {
                    return Err(format!("Missing value for {arg}"));
                };
                (arg, val)
            }
        };
        let slot = match flag.as_str() {
            "--id" => &mut id,
            "--requester" => &mut requester,
            "--basis" => &mut basis,
            _ => return Err(format!("Unknown argument: {flag}")),
        };
        if slot.is_some() {
            return Err(format!("Duplicate argument: {flag}"));
        }
        *slot = Some(value);
    }

    let raw_id = id.ok_or_else(|| "Missing --id".to_owned())?;
    let parsed_id = Uuid::parse_str(&raw_id).map_err(|_| format!("Invalid --id UUID: {raw_id}"))?;
    let requester = validate_non_empty("requester", &requester.unwrap_or_default())?;
    let basis = validate_non_empty("basis", &basis.unwrap_or_default())?;

    Ok(ExportUserArgs {
        id: parsed_id,
        requester,
        basis,
    })
}

fn validate_non_empty(field: &str, raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("--{field} must not be empty"));
    }
    Ok(trimmed.to_owned())
}

pub async fn export_user(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
    requester: &str,
    basis: &str,
) -> Result<UserExport, AppError> {
    let requester =
        validate_non_empty("requester", requester).map_err(|err| AppError::bad_request(&err))?;
    let basis = validate_non_empty("basis", basis).map_err(|err| AppError::bad_request(&err))?;
    let now_ms = instant_ms(clock.now())?;
    let user_str = user_id.to_string();

    let mut tx = pool.begin().await?;
    let Some(profile) = user_queries::fetch_profile(&mut tx, &user_str).await? else {
        return Err(AppError::not_found("User not found"));
    };

    let request_id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "DataRequest" (id, "userId", requester, basis, "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3, $4, to_timestamp($5::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(request_id.to_string())
    .bind(&user_str)
    .bind(&requester)
    .bind(&basis)
    .bind(now_ms)
    .execute(&mut *tx)
    .await?;

    let bookings = user_queries::fetch_bookings(&mut tx, &user_str).await?;
    let matches = user_queries::fetch_matches(&mut tx, &user_str).await?;
    let ratings = activity_queries::fetch_ratings(&mut tx, &user_str).await?;
    let notifications = activity_queries::fetch_notifications(&mut tx, &user_str).await?;
    let auth_events = activity_queries::fetch_auth_events(&mut tx, &user_str).await?;
    tx.commit().await?;

    Ok(UserExport {
        request_id,
        exported_at: iso_from_ms(now_ms)?,
        requester,
        basis,
        profile,
        bookings,
        matches,
        ratings,
        notifications,
        auth_events,
    })
}
