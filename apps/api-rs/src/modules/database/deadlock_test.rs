#![allow(clippy::expect_used)]

use std::borrow::Cow;
use std::cell::Cell;
use std::fmt;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::Error;
use sqlx::error::{DatabaseError, ErrorKind};

use super::{conflict_on_deadlock, is_deadlock, is_exclusion_violation, retry_on_deadlock};
use crate::error::AppError;

const BUSY: &str = "Yêu cầu đang được xử lý, hãy thử lại";

#[derive(Debug)]
struct Fake(&'static str);

impl fmt::Display for Fake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "fake {}", self.0)
    }
}

impl std::error::Error for Fake {}

impl DatabaseError for Fake {
    fn message(&self) -> &str {
        "fake"
    }
    fn code(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed(self.0))
    }
    fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
        self
    }
    fn as_error_mut(&mut self) -> &mut (dyn std::error::Error + Send + Sync + 'static) {
        self
    }
    fn into_error(self: Box<Self>) -> Box<dyn std::error::Error + Send + Sync + 'static> {
        self
    }
    fn kind(&self) -> ErrorKind {
        ErrorKind::Other
    }
}

fn state(code: &'static str) -> Error {
    Error::Database(Box::new(Fake(code)))
}

#[test]
fn ac_6_detects_deadlock_and_exclusion_by_sqlstate() {
    assert!(is_deadlock(&state("40P01")));
    assert!(!is_deadlock(&state("23P01")));
    assert!(is_exclusion_violation(&state("23P01")));
    assert!(!is_exclusion_violation(&Error::RowNotFound));
}

#[tokio::test]
async fn ac_6a_retry_runs_the_work_once_more_after_a_deadlock() {
    let calls = Cell::new(0);
    let out = retry_on_deadlock(
        || {
            calls.set(calls.get() + 1);
            let first = calls.get() == 1;
            async move { if first { Err(state("40P01")) } else { Ok("ok") } }
        },
        Some(BUSY),
    )
    .await;
    assert_eq!(out.expect("ok"), "ok");
    assert_eq!(calls.get(), 2);
}

#[tokio::test]
async fn ac_6b_retry_answers_409_after_two_deadlocks_and_runs_other_errors_once() {
    let calls = Cell::new(0);
    let out: Result<(), _> = retry_on_deadlock(
        || {
            calls.set(calls.get() + 1);
            async { Err(state("40P01")) }
        },
        Some(BUSY),
    )
    .await;
    assert_eq!(out.expect_err("409").status(), StatusCode::CONFLICT);
    assert_eq!(calls.get(), 2);

    let once = Cell::new(0);
    let other: Result<(), _> = retry_on_deadlock(
        || {
            once.set(once.get() + 1);
            async { Err(Error::RowNotFound) }
        },
        Some(BUSY),
    )
    .await;
    assert_eq!(
        other.expect_err("500").status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
    assert_eq!(once.get(), 1);
}

#[tokio::test]
async fn ac_6c_conflict_on_deadlock_answers_409_after_one_deadlock() {
    let out: Result<(), _> = conflict_on_deadlock(|| async { Err(state("40P01")) }, BUSY).await;
    assert_eq!(out.expect_err("409").status(), StatusCode::CONFLICT);
    let ok = conflict_on_deadlock(|| async { Ok::<_, Error>(1) }, BUSY).await;
    assert_eq!(ok.expect("ok"), 1);
}

#[tokio::test]
async fn ac_6d_domain_app_error_passes_through_without_retry_or_conflict() {
    let calls = Cell::new(0);
    let retried: Result<(), AppError> = retry_on_deadlock(
        || {
            calls.set(calls.get() + 1);
            async { Err(AppError::message(StatusCode::BAD_REQUEST, "domain")) }
        },
        Some(BUSY),
    )
    .await;
    assert_eq!(calls.get(), 1);
    let error = retried.expect_err("domain error");
    assert!(matches!(
        &error,
        AppError::Http { status, body }
            if *status == StatusCode::BAD_REQUEST && *body == json!({ "message": "domain" })
    ));

    let conflicted: Result<(), AppError> = conflict_on_deadlock(
        || async { Err(AppError::message(StatusCode::UNPROCESSABLE_ENTITY, "other")) },
        BUSY,
    )
    .await;
    let error = conflicted.expect_err("domain error");
    assert!(matches!(
        &error,
        AppError::Http { status, body }
            if *status == StatusCode::UNPROCESSABLE_ENTITY
                && *body == json!({ "message": "other" })
    ));
}
