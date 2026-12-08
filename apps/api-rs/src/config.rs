use std::net::{IpAddr, Ipv4Addr, SocketAddr};

pub const DEFAULT_PORT: u16 = 3001;
pub const DEFAULT_POOL_MAX: u32 = 2;
pub const DEFAULT_HEALTH_POOL_MAX: u32 = 1;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub addr: SocketAddr,
    pub pool_max: u32,
    pub health_pool_max: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingDatabaseUrl,
    BadPort(String),
    BadHost(String),
    BadPool(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingDatabaseUrl => write!(f, "DATABASE_URL is not set"),
            Self::BadPort(v) => write!(f, "RUST_PORT is not a port number: {v}"),
            Self::BadHost(v) => write!(f, "RUST_HOST is not an IP address: {v}"),
            Self::BadPool(v) => write!(f, "pool size is not a number from 1 to 6: {v}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let database_url = get("DATABASE_URL")
            .filter(|v| !v.is_empty())
            .ok_or(ConfigError::MissingDatabaseUrl)?;
        let port = match get("RUST_PORT") {
            Some(v) => v.parse::<u16>().map_err(|_| ConfigError::BadPort(v))?,
            None => DEFAULT_PORT,
        };
        let host = match get("RUST_HOST") {
            Some(v) => v.parse::<IpAddr>().map_err(|_| ConfigError::BadHost(v))?,
            None => IpAddr::V4(Ipv4Addr::LOCALHOST),
        };
        let pool = |key: &str, default: u32| match get(key) {
            Some(v) => match v.parse::<u32>() {
                Ok(n) if (1..=6).contains(&n) => Ok(n),
                _ => Err(ConfigError::BadPool(v)),
            },
            None => Ok(default),
        };
        Ok(Self {
            database_url,
            addr: SocketAddr::new(host, port),
            pool_max: pool("RUST_POOL_MAX", DEFAULT_POOL_MAX)?,
            health_pool_max: pool("RUST_HEALTH_POOL_MAX", DEFAULT_HEALTH_POOL_MAX)?,
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }
}
