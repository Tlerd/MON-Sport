mod common;

use common::{DB_LOCK, TestResult, db_url};
use monsport_api::seed::{build_demo_data, seed_database, validate_local_seed_url};
use monsport_api::shared::booking_time::{DAY_MS, HOUR_MS, MINUTE_MS, VN_OFFSET_MS, to_unix_ms};
use monsport_api::shared::messages::LEGAL_DOCS_VERSION;
use sqlx::Connection;
use sqlx::PgConnection;
use time::{Date, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

#[test]
fn seed_refuses_non_local_host_and_host_query_param() {
    assert!(validate_local_seed_url("postgresql://u:p@localhost:5432/monsport").is_ok());
    assert!(validate_local_seed_url("postgres://u:p@127.0.0.1:55432/monsport").is_ok());

    for bad in [
        "",
        "not-a-url",
        "mysql://u:p@localhost:3306/x",
        "postgresql://u:p@db.example.com:5432/x",
        "postgresql://u:p@localhost.example.com:5432/x",
        "postgresql://u:p@localhost:5432/x?host=db.example.com",
        "postgresql://u:p@localhost/monsport?host=/cloudsql/p:r:i",
        "postgresql://u:p@127.0.0.1:5432/x?sslmode=disable&HOST=db.example.com",
    ] {
        let err = validate_local_seed_url(bad).expect_err(bad);
        assert!(err.to_string().contains("localhost"), "{bad}: {err}");
    }
}

#[test]
fn ac_seed_refuses_hostaddr_query_param() {
    for bad in [
        "postgresql://u:p@localhost:5432/x?hostaddr=192.0.2.1",
        "postgresql://u:p@127.0.0.1:5432/x?sslmode=disable&HOSTADDR=203.0.113.1",
    ] {
        let err = validate_local_seed_url(bad).expect_err(bad);
        assert!(err.to_string().contains("localhost"), "{bad}: {err}");
    }
}

#[test]
fn demo_builder_keeps_future_vn_windows_and_non_overlapping_courts() -> TestResult {
    let date = Date::from_calendar_date(2026, Month::November, 16)?;
    let offset = UtcOffset::from_hms(7, 0, 0)?;
    for hour_now in [0_u8, 5, 12, 23] {
        let now = PrimitiveDateTime::new(date, Time::from_hms(hour_now, 30, 0)?)
            .assume_offset(offset)
            .to_offset(UtcOffset::UTC);
        let data = build_demo_data(now)?;
        let now_ms = to_unix_ms(now);
        let max_ms = now_ms + 8 * DAY_MS;

        for b in &data.bookings {
            let start_ms = to_unix_ms(b.start_at);
            let end_ms = to_unix_ms(b.end_at);
            assert!(start_ms > now_ms);
            assert!(start_ms < max_ms);
            let start_min = (start_ms + VN_OFFSET_MS)
                .div_euclid(MINUTE_MS)
                .rem_euclid(1440);
            let end_min = (end_ms + VN_OFFSET_MS)
                .div_euclid(MINUTE_MS)
                .rem_euclid(1440);
            assert!(start_min >= 360);
            assert!(end_min <= 1380);
            if let Some(deadline) = b.confirm_deadline {
                assert!(to_unix_ms(deadline) > now_ms);
            }
            assert!(end_ms - start_ms >= HOUR_MS);
        }

        let mut sorted = data.bookings.clone();
        sorted.sort_by_key(|b| to_unix_ms(b.start_at));
        for (i, a) in sorted.iter().enumerate() {
            for b in &sorted[i + 1..] {
                if a.court_id == b.court_id {
                    assert!(to_unix_ms(b.start_at) >= to_unix_ms(a.end_at));
                }
            }
        }
    }
    Ok(())
}

#[tokio::test]
async fn seed_database_populates_and_reruns_idempotently() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let url = db_url();
    let now = OffsetDateTime::now_utc();
    let first = seed_database(&url, "test-password", now).await?;
    assert_eq!(first.accounts, 14);
    assert_eq!(first.venues, 3);
    assert_eq!(first.matches, 12);

    let second = seed_database(&url, "test-password", now).await?;
    assert_eq!(second, first);

    let mut conn = PgConnection::connect(&url).await?;
    let bad_matches: i64 = sqlx::query_scalar(
        r#"SELECT count(*) FROM "Match" m
           WHERE m."joinedCount" <> (SELECT count(*) FROM "MatchPlayer" p WHERE p."matchId" = m.id AND p.status = 'ACTIVE')
              OR m."joinedCount" >= m.capacity
              OR NOT EXISTS (SELECT 1 FROM "MatchPlayer" p WHERE p."matchId" = m.id AND p."userId" = m."hostId" AND p.status = 'ACTIVE')"#,
    )
    .fetch_one(&mut conn)
    .await?;
    assert_eq!(bad_matches, 0);

    let (users, levels, pending_bookings, approval_matches, pending_requests): (
        i64,
        i64,
        i64,
        i64,
        i64,
    ) = sqlx::query_as(
        r#"SELECT (SELECT count(*) FROM "User" WHERE role = 'USER'),
                  (SELECT count(DISTINCT "skillLevel") FROM "User" WHERE role = 'USER'),
                  (SELECT count(*) FROM "Booking" WHERE status = 'PENDING'),
                  (SELECT count(*) FROM "Match" WHERE "joinMode" = 'APPROVAL'),
                  (SELECT count(*) FROM "MatchPlayer" WHERE status = 'PENDING')"#,
    )
    .fetch_one(&mut conn)
    .await?;
    assert!(users >= 8);
    assert_eq!(levels, 3);
    assert!(pending_bookings >= 3);
    assert!(approval_matches >= 2);
    assert!(pending_requests >= 1);

    let bad_consent: i64 = sqlx::query_scalar(
        r#"SELECT count(*) FROM "User"
           WHERE (role = 'ADMIN' AND ("consentVersion" IS NOT NULL OR "consentAt" IS NOT NULL))
              OR (role <> 'ADMIN' AND ("consentVersion" IS DISTINCT FROM $1 OR "consentAt" IS NULL))"#,
    )
    .bind(LEGAL_DOCS_VERSION)
    .fetch_one(&mut conn)
    .await?;
    assert_eq!(bad_consent, 0);
    Ok(())
}
