#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, unsafe_code)]

pub mod app;
pub mod config;
pub mod error;
pub mod modules;
pub mod shared;

pub use app::{AppState, build_router};
pub use config::Config;
pub use error::AppError;
