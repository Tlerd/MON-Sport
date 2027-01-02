mod common;

use axum::http::StatusCode;
use common::{DB_LOCK, Harness, Reply, TestResult, at, message};
use serde_json::{Value, json};
use uuid::Uuid;

struct World {
    h: Harness,
    admin: Uuid,
    owner_a: Uuid,
    owner_b: Uuid,
    user_a: Uuid,
    user_b: Uuid,
    venue_a: Uuid,
    court_a: Uuid,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-11-20T10:00:00+07:00")?).await?;
    let admin = h.user("admin", "0900000000", "ADMIN", None).await?;
    let owner_a = h.user("ownerA", "0912345678", "OWNER", None).await?;
    let owner_b = h.user("ownerB", "0912345679", "OWNER", None).await?;
    let user_a = h.user("userA", "0901234567", "USER", None).await?;
    let user_b = h.user("userB", "0901234568", "USER", None).await?;
    let venue_a = h.venue(owner_a, "Venue A", "0911111111", 360, 1380).await?;
    let venue_b = h.venue(owner_b, "Venue B", "0922222222", 360, 1380).await?;
    let court_a = h.court(venue_a, "Sân 1", 80_000, 120_000).await?;
    h.court(venue_b, "Sân 1", 80_000, 120_000).await?;
    Ok(World {
        h,
        admin,
        owner_a,
        owner_b,
        user_a,
        user_b,
        venue_a,
        court_a,
    })
}

impl World {
    async fn booking(&self, who: Uuid, status: &str) -> TestResult<Uuid> {
        let id = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal",
                                      "confirmDeadline", "confirmedAt", "createdAt")
               VALUES ($1::text::uuid, $2::text::uuid, '2026-11-20T20:00:00+07:00', '2026-11-20T21:00:00+07:00',
                       $3::"BookingStatus", 'APP', $4::text::uuid, 80000,
                       CASE WHEN $3 = 'PENDING' THEN '2026-11-20T18:00:00+07:00'::timestamptz END,
                       CASE WHEN $3 = 'CONFIRMED' THEN '2026-11-20T08:00:00+07:00'::timestamptz END,
                       '2026-11-20T08:00:00+07:00')"#,
        )
        .bind(id.to_string())
        .bind(self.court_a.to_string())
        .bind(status)
        .bind(who.to_string())
        .execute(&self.h.pool)
        .await?;
        Ok(id)
    }

    async fn hosted_match(&self) -> TestResult<Uuid> {
        let booking = self.booking(self.user_a, "CONFIRMED").await?;
        let id = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", "joinedCount", "joinMode")
               VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, 'BADMINTON', 4, 50000, 1, 'APPROVAL')"#,
        )
        .bind(id.to_string())
        .bind(booking.to_string())
        .bind(self.user_a.to_string())
        .execute(&self.h.pool)
        .await?;
        for (user, status, joined) in [
            (self.user_a, "ACTIVE", "2026-11-20T09:00:00+07:00"),
            (self.admin, "PENDING", "2026-11-20T09:30:00+07:00"),
        ] {
            sqlx::query(
                r#"INSERT INTO "MatchPlayer" ("matchId", "userId", status, "joinedAt")
                   VALUES ($1::text::uuid, $2::text::uuid, $3::"MatchPlayerStatus", $4::timestamptz)"#,
            )
            .bind(id.to_string())
            .bind(user.to_string())
            .bind(status)
            .bind(joined)
            .execute(&self.h.pool)
            .await?;
        }
        Ok(id)
    }

    async fn insert(&self, sql: &str, owner: Uuid) -> TestResult<Uuid> {
        let id = Uuid::now_v7();
        sqlx::query(sql)
            .bind(id.to_string())
            .bind(owner.to_string())
            .execute(&self.h.pool)
            .await?;
        Ok(id)
    }

    async fn row(&self, table: &str, id: Uuid) -> TestResult<Value> {
        let sql = format!(r#"SELECT row_to_json(t) FROM "{table}" t WHERE id = $1::text::uuid"#);
        Ok(sqlx::query_scalar(&sql)
            .bind(id.to_string())
            .fetch_one(&self.h.pool)
            .await?)
    }

    async fn players(&self, id: Uuid) -> TestResult<Value> {
        Ok(sqlx::query_scalar(
            r#"SELECT json_agg(p ORDER BY "joinedAt") FROM "MatchPlayer" p WHERE "matchId" = $1::text::uuid"#,
        )
        .bind(id.to_string())
        .fetch_one(&self.h.pool)
        .await?)
    }

    async fn call(
        &self,
        method: &str,
        path: &str,
        who: Uuid,
        body: Option<Value>,
    ) -> TestResult<Reply> {
        self.h.call(method, path, Some(who), body).await
    }
}

fn assert_denied(reply: &Reply) {
    assert!(
        reply.status == StatusCode::FORBIDDEN || reply.status == StatusCode::NOT_FOUND,
        "expected 403 or 404, got {} {}",
        reply.status,
        reply.body
    );
    assert!(
        !message(reply).starts_with("Cannot "),
        "the route does not exist: {}",
        reply.body
    );
}

async fn denied_and_unchanged(
    w: &World,
    table: &str,
    id: Uuid,
    method: &str,
    path: &str,
    who: Uuid,
    body: Option<Value>,
) -> TestResult<Reply> {
    let before = w.row(table, id).await?;
    let reply = w.call(method, path, who, body).await?;
    assert_denied(&reply);
    assert_eq!(w.row(table, id).await?, before, "{table} {id} changed");
    Ok(reply)
}

#[tokio::test]
async fn idor_1_user_b_cannot_cancel_the_booking_of_user_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.booking(w.user_a, "PENDING").await?;
    let path = format!("/api/bookings/{id}/cancel");
    denied_and_unchanged(&w, "Booking", id, "POST", &path, w.user_b, None).await?;
    Ok(())
}

#[tokio::test]
async fn idor_2_user_b_cannot_mark_the_notification_of_user_a_read() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let booking = w.booking(w.user_a, "PENDING").await?;
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Notification" (id, "userId", type, "bookingId")
           VALUES ($1::text::uuid, $2::text::uuid, 'BOOKING_REQUESTED', $3::text::uuid)"#,
    )
    .bind(id.to_string())
    .bind(w.user_a.to_string())
    .bind(booking.to_string())
    .execute(&w.h.pool)
    .await?;
    let path = format!("/api/notifications/{id}/read");
    denied_and_unchanged(&w, "Notification", id, "POST", &path, w.user_b, None).await?;
    Ok(())
}

#[tokio::test]
async fn idor_3_user_b_cannot_revoke_the_access_token_of_user_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w
        .insert(
            r#"INSERT INTO "AccessToken" (id, "userId", name, scope, prefix, "tokenHash", "expiresAt")
               VALUES ($1::text::uuid, $2::text::uuid, 'bot', 'READ', 'mst_abcdefgh', repeat('a', 64),
                       '2026-11-20T23:00:00+07:00')"#,
            w.user_a,
        )
        .await?;
    let path = format!("/api/me/access-tokens/{id}");
    denied_and_unchanged(&w, "AccessToken", id, "DELETE", &path, w.user_b, None).await?;
    Ok(())
}

#[tokio::test]
async fn idor_4_user_b_cannot_revoke_the_oauth_connection_of_user_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w
        .insert(
            r#"INSERT INTO "OAuthConnection" (id, "userId", "clientId", "clientName", scope, "accessTokenHash", "accessExpiresAt")
               VALUES ($1::text::uuid, $2::text::uuid, 'https://client.example', 'Client', 'READ', repeat('b', 64),
                       '2026-11-20T23:00:00+07:00')"#,
            w.user_a,
        )
        .await?;
    let path = format!("/api/me/oauth-connections/{id}");
    denied_and_unchanged(&w, "OAuthConnection", id, "DELETE", &path, w.user_b, None).await?;
    Ok(())
}

#[tokio::test]
async fn idor_5_user_b_cannot_list_the_join_requests_of_a_match_of_user_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.hosted_match().await?;
    let reply = w
        .call(
            "GET",
            &format!("/api/matches/{id}/requests"),
            w.user_b,
            None,
        )
        .await?;
    assert_denied(&reply);
    assert!(!reply.body.to_string().contains(&w.admin.to_string()));
    Ok(())
}

#[tokio::test]
async fn idor_6_user_b_cannot_approve_a_join_request_of_a_match_of_user_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.hosted_match().await?;
    let players = w.players(id).await?;
    let path = format!("/api/matches/{id}/requests/{}/approve", w.admin);
    denied_and_unchanged(&w, "Match", id, "POST", &path, w.user_b, None).await?;
    assert_eq!(w.players(id).await?, players);
    Ok(())
}

#[tokio::test]
async fn idor_7_user_b_cannot_cancel_a_match_of_user_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.hosted_match().await?;
    let path = format!("/api/matches/{id}/cancel");
    denied_and_unchanged(&w, "Match", id, "POST", &path, w.user_b, None).await?;
    Ok(())
}

#[tokio::test]
async fn idor_8_owner_b_cannot_update_the_venue_of_owner_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/owner/venues/{}", w.venue_a);
    let body = Some(json!({ "opensAt": 420 }));
    denied_and_unchanged(&w, "Venue", w.venue_a, "PATCH", &path, w.owner_b, body).await?;
    Ok(())
}

#[tokio::test]
async fn idor_9_owner_b_cannot_confirm_a_booking_at_the_venue_of_owner_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.booking(w.user_a, "PENDING").await?;
    let path = format!("/api/owner/bookings/{id}/confirm");
    denied_and_unchanged(&w, "Booking", id, "POST", &path, w.owner_b, None).await?;
    Ok(())
}

#[tokio::test]
async fn idor_10_owner_b_cannot_reject_a_booking_at_the_venue_of_owner_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.booking(w.user_a, "PENDING").await?;
    let path = format!("/api/owner/bookings/{id}/reject");
    denied_and_unchanged(&w, "Booking", id, "POST", &path, w.owner_b, Some(json!({}))).await?;
    Ok(())
}

#[tokio::test]
async fn idor_11_owner_b_cannot_mark_a_booking_at_the_venue_of_owner_a_paid() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.booking(w.user_a, "CONFIRMED").await?;
    let path = format!("/api/owner/bookings/{id}/paid");
    let body = Some(json!({ "paidAtVenue": true }));
    denied_and_unchanged(&w, "Booking", id, "PATCH", &path, w.owner_b, body).await?;
    Ok(())
}

#[tokio::test]
async fn idor_12_owner_b_cannot_read_the_financials_of_the_venue_of_owner_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    w.booking(w.user_a, "CONFIRMED").await?;
    let path = format!("/api/owner/venues/{}/financials", w.venue_a);
    let reply = w.call("GET", &path, w.owner_b, None).await?;
    assert_denied(&reply);
    assert!(reply.body.get("chartData").is_none());
    assert!(reply.body.get("revenue").is_none());
    let own = w.call("GET", &path, w.owner_a, None).await?;
    assert_eq!(own.status, StatusCode::OK, "{}", own.body);
    Ok(())
}

#[tokio::test]
async fn idor_13_owner_b_cannot_lock_a_staff_member_of_owner_a() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let staff =
        w.h.user("staff", "0933333333", "STAFF", Some(w.venue_a))
            .await?;
    let path = format!("/api/owner/staff/{staff}/lock");
    denied_and_unchanged(&w, "User", staff, "POST", &path, w.owner_b, None).await?;
    Ok(())
}

#[tokio::test]
async fn idor_14_a_user_cannot_lock_an_account() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/admin/users/{}/lock", w.user_a);
    let reply = denied_and_unchanged(&w, "User", w.user_a, "POST", &path, w.user_b, None).await?;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    Ok(())
}
