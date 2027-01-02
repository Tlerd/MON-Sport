use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use sqlx::PgPool;

use crate::config::{Config, DEV_SESSION_SECRET};
use crate::modules::auth::Passwords;
use crate::modules::auth::google::{self, GoogleState};
use crate::modules::database::Clock;
use crate::modules::express_parity::express_parity_with_static;
use crate::modules::matches::lobby::Lobby;
use crate::modules::oauth::OAuthState;
use crate::modules::otp::OtpState;
use crate::modules::push::Vapid;
use crate::modules::{
    access_tokens, admin, auth, bookings, finance, health, matches, mcp, notifications, oauth,
    push, staff, venues, write_limit,
};
use crate::serve_web::StaticDirs;

#[derive(Clone)]
pub struct AuthState {
    pub session_secret: Arc<str>,
    pub secure_cookies: bool,
    pub passwords: Passwords,
}

impl std::fmt::Debug for AuthState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthState")
            .field("session_secret", &"[REDACTED]")
            .field("secure_cookies", &self.secure_cookies)
            .field("passwords", &self.passwords)
            .finish()
    }
}

impl Default for AuthState {
    fn default() -> Self {
        Self::new(DEV_SESSION_SECRET, false)
    }
}

impl AuthState {
    pub fn new(session_secret: &str, secure_cookies: bool) -> Self {
        Self {
            session_secret: Arc::from(session_secret),
            secure_cookies,
            passwords: Passwords::new(),
        }
    }

    pub fn from_config(config: &Config) -> Self {
        Self::new(&config.session_secret, config.is_production)
    }
}

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub health_pool: PgPool,
    pub clock: Arc<dyn Clock>,
    pub auth: AuthState,
    pub lobby: Lobby,
    pub vapid: Option<Arc<Vapid>>,
    pub oauth: OAuthState,
    pub otp: OtpState,
    pub google: GoogleState,
}

impl AppState {
    pub fn new(db: PgPool, health_pool: PgPool, clock: Arc<dyn Clock>) -> Self {
        Self {
            db,
            health_pool,
            clock,
            auth: AuthState::default(),
            lobby: Lobby::default(),
            vapid: None,
            oauth: OAuthState::default(),
            otp: OtpState::default(),
            google: GoogleState::default(),
        }
    }
}

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(health::get))
        .route("/api/venues", get(venues::list_venues))
        .route(
            "/api/courts/{id}/availability",
            get(venues::get_availability),
        )
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/auth/me", get(auth::me))
        .route("/api/auth/consent", post(auth::consent))
        .merge(google::router())
        .merge(venues::owner_router())
        .merge(bookings::router())
        .merge(matches::handlers::router())
        .merge(staff::router())
        .merge(admin::router())
        .merge(access_tokens::router())
        .merge(notifications::router())
        .merge(push::router())
        .merge(oauth::router())
        .merge(finance::router())
        .merge(mcp::router())
        .layer(DefaultBodyLimit::max(auth::extract::MAX_JSON_BYTES))
}

pub fn with_state(router: Router<AppState>, state: AppState) -> Router {
    router
        .layer(from_fn_with_state(state.clone(), write_limit::limit_writes))
        .with_state(state)
}

pub fn build_router_with_static(state: AppState, static_dirs: StaticDirs) -> Router {
    express_parity_with_static(with_state(api_router(), state), static_dirs)
}

pub fn build_router(state: AppState) -> Router {
    build_router_with_static(state, StaticDirs::default())
}
