use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

use crate::modules::auth::google::GoogleConfig;
use crate::modules::otp::OtpConfig;
use crate::modules::push::{Vapid, push_timeout};

pub const DEFAULT_PORT: u16 = 3001;
pub const DEFAULT_POOL_MAX: u32 = 2;
pub const DEFAULT_HEALTH_POOL_MAX: u32 = 1;
const LOBBY_STREAM_PATH: &str = "/api/matches/stream";
const PUSH_PATH: &str = "/api/push";
pub const DEV_SESSION_SECRET: &str = "local-development-only";

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub addr: SocketAddr,
    pub pool_max: u32,
    pub health_pool_max: u32,
    pub session_secret: String,
    pub is_production: bool,
    pub lobby_listen: bool,
    pub push_listen: bool,
    pub push_timeout: Duration,
    pub vapid: Option<Vapid>,
    pub public_origin: Option<String>,
    pub cimd_hosts: Option<String>,
    pub otp: OtpConfig,
    pub google: GoogleConfig,
    pub web_dist: Option<PathBuf>,
    pub mobile_dist: Option<PathBuf>,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &"[REDACTED]")
            .field("addr", &self.addr)
            .field("pool_max", &self.pool_max)
            .field("health_pool_max", &self.health_pool_max)
            .field("session_secret", &"[REDACTED]")
            .field("is_production", &self.is_production)
            .field("lobby_listen", &self.lobby_listen)
            .field("push_listen", &self.push_listen)
            .field("push_timeout", &self.push_timeout)
            .field("vapid", &self.vapid)
            .field("public_origin", &self.public_origin)
            .field("cimd_hosts", &self.cimd_hosts)
            .field("otp", &self.otp)
            .field("google", &self.google)
            .field("web_dist", &self.web_dist)
            .field("mobile_dist", &self.mobile_dist)
            .finish()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingDatabaseUrl,
    BadPort(String),
    BadHost(String),
    BadPool(String),
    InvalidSessionSecret,
    DevOtpInProduction,
    MissingEsmsConfig,
    PartialGoogleConfig,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingDatabaseUrl => write!(f, "DATABASE_URL is not set"),
            Self::BadPort(v) => write!(f, "RUST_PORT or PORT is not a port number: {v}"),
            Self::BadHost(v) => write!(f, "RUST_HOST is not an IP address: {v}"),
            Self::BadPool(v) => write!(f, "pool size is not a number from 1 to 6: {v}"),
            Self::InvalidSessionSecret => write!(
                f,
                "SESSION_SECRET must be set to a random value of 32 characters or more in production."
            ),
            Self::DevOtpInProduction => write!(f, "OTP_PROVIDER must not be dev in production."),
            Self::MissingEsmsConfig => write!(
                f,
                "ESMS_API_KEY, ESMS_SECRET_KEY, and ESMS_BRANDNAME must be set when OTP_PROVIDER is esms."
            ),
            Self::PartialGoogleConfig => write!(
                f,
                "GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET, and GOOGLE_REDIRECT_URI must all be set if any is set."
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

pub fn serves_lobby_stream(rust_routes: Option<&str>) -> bool {
    serves(rust_routes, LOBBY_STREAM_PATH)
}

pub fn serves_push(rust_routes: Option<&str>) -> bool {
    serves(rust_routes, PUSH_PATH)
}

fn serves(rust_routes: Option<&str>, path: &str) -> bool {
    let routes: Vec<&str> = rust_routes
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|route| route.starts_with('/'))
        .collect();
    routes.is_empty()
        || routes.iter().any(|route| {
            path.strip_prefix(route)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
}

pub fn assert_session_secret(
    is_production: bool,
    raw_secret: Option<&str>,
) -> Result<(), ConfigError> {
    if !is_production {
        return Ok(());
    }
    let value = raw_secret.unwrap_or("");
    if value.encode_utf16().count() < 32 || value == DEV_SESSION_SECRET {
        return Err(ConfigError::InvalidSessionSecret);
    }
    Ok(())
}

impl Config {
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let database_url = get("DATABASE_URL")
            .filter(|v| !v.is_empty())
            .ok_or(ConfigError::MissingDatabaseUrl)?;
        let rust_port = get("RUST_PORT").filter(|v| !v.is_empty());
        let env_port = get("PORT").filter(|v| !v.is_empty());
        let (port, has_front_port) = match rust_port {
            Some(v) => (
                v.parse::<u16>().map_err(|_| ConfigError::BadPort(v))?,
                false,
            ),
            None => match env_port {
                Some(v) => (v.parse::<u16>().map_err(|_| ConfigError::BadPort(v))?, true),
                None => (DEFAULT_PORT, false),
            },
        };
        let host = match get("RUST_HOST").filter(|v| !v.is_empty()) {
            Some(v) => v.parse::<IpAddr>().map_err(|_| ConfigError::BadHost(v))?,
            None if has_front_port => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            None => IpAddr::V4(Ipv4Addr::LOCALHOST),
        };
        let pool = |key: &str, default: u32| match get(key) {
            Some(v) => match v.parse::<u32>() {
                Ok(n) if (1..=6).contains(&n) => Ok(n),
                _ => Err(ConfigError::BadPool(v)),
            },
            None => Ok(default),
        };
        let is_production = matches!(get("NODE_ENV").as_deref(), Some("production"))
            || get("K_SERVICE").is_some_and(|v| !v.is_empty());
        let raw_secret = get("SESSION_SECRET");
        assert_session_secret(is_production, raw_secret.as_deref())?;
        let otp = OtpConfig::from_lookup(&get, is_production)?;
        let google = GoogleConfig::from_lookup(&get)?;
        let session_secret = raw_secret
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| DEV_SESSION_SECRET.to_owned());
        Ok(Self {
            database_url,
            addr: SocketAddr::new(host, port),
            pool_max: pool("RUST_POOL_MAX", DEFAULT_POOL_MAX)?,
            health_pool_max: pool("RUST_HEALTH_POOL_MAX", DEFAULT_HEALTH_POOL_MAX)?,
            session_secret,
            is_production,
            lobby_listen: serves_lobby_stream(get("RUST_ROUTES").as_deref()),
            push_listen: serves_push(get("RUST_ROUTES").as_deref()),
            push_timeout: push_timeout(get("PUSH_TIMEOUT_MS").as_deref()),
            vapid: Vapid::from_lookup(&get),
            public_origin: get("PUBLIC_ORIGIN"),
            cimd_hosts: get("OAUTH_CIMD_HOSTS"),
            otp,
            google,
            web_dist: get("WEB_DIST").filter(|v| !v.is_empty()).map(PathBuf::from),
            mobile_dist: get("MOBILE_DIST")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from),
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }
}
