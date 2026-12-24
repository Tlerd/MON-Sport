use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;

use crate::app::AppState;
use crate::modules::auth::google::{GoogleConfig, Provider, TestSetup};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoogleBody {
    enabled: Option<bool>,
    #[serde(default)]
    client_id: String,
    #[serde(default)]
    client_secret: String,
    #[serde(default)]
    redirect_uri: String,
    provider: Option<Provider>,
    discovery_url: Option<String>,
}

async fn configure(State(state): State<AppState>, Json(body): Json<GoogleBody>) -> StatusCode {
    state
        .google
        .set_test_setup(body.enabled.map(|enabled| TestSetup {
            config: GoogleConfig {
                enabled,
                client_id: body.client_id,
                client_secret: body.client_secret,
                redirect_uri: body.redirect_uri,
            },
            provider: body.provider,
            discovery_url: body.discovery_url,
        }));
    StatusCode::NO_CONTENT
}

pub(super) fn router() -> Router<AppState> {
    Router::new().route("/api/__test/google", post(configure))
}
