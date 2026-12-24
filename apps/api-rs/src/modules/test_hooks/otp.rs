use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::otp::{EsmsCredentials, OtpConfig, OtpProvider, OtpService};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProviderBody {
    esms_url: Option<String>,
    daily_cap: Option<f64>,
}

#[derive(Deserialize)]
struct CodeBody {
    phone: String,
    purpose: String,
    #[serde(default)]
    code: String,
}

async fn configure(State(state): State<AppState>, Json(body): Json<ProviderBody>) -> StatusCode {
    let server = state.otp.server_config();
    let changed = body.esms_url.is_some() || body.daily_cap.is_some();
    state.otp.set_test_config(changed.then(|| OtpConfig {
        provider: match &body.esms_url {
            Some(url) => OtpProvider::Esms(
                EsmsCredentials::new("test-key", "test-secret", "MONSPORT").with_endpoint(url),
            ),
            None => server.provider.clone(),
        },
        daily_cap: body.daily_cap.unwrap_or(server.daily_cap),
    }));
    StatusCode::NO_CONTENT
}

async fn issue(
    State(state): State<AppState>,
    Json(body): Json<CodeBody>,
) -> Result<Json<Value>, AppError> {
    let resend_after = OtpService::from_state(&state)
        .issue(&body.phone, &body.purpose)
        .await?;
    Ok(Json(json!({ "resendAfter": resend_after })))
}

async fn consume(
    State(state): State<AppState>,
    Json(body): Json<CodeBody>,
) -> Result<StatusCode, AppError> {
    let otp = OtpService::from_state(&state);
    let hash = otp
        .verify_code(&body.phone, &body.purpose, &body.code)
        .await?;
    let mut tx = state.db.begin().await?;
    otp.delete_code(&mut tx, &body.phone, &body.purpose, &hash)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/api/__test/otp", post(configure))
        .route("/api/__test/otp/issue", post(issue))
        .route("/api/__test/otp/consume", post(consume))
}
