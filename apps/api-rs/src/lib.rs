#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, unsafe_code)]

pub mod app;
pub mod config;
pub mod error;
pub mod modules;
pub mod security_headers;
pub mod seed;
pub mod serve_web;
pub mod shared;
pub mod static_files;

pub use app::{AppState, build_router, build_router_with_static};
pub use config::Config;
pub use error::AppError;
pub use serve_web::StaticDirs;
