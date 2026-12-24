#![allow(dead_code)]

use serde_json::{Value, json};
use uuid::Uuid;

use super::common::{Harness, Reply, TestResult, at};

pub struct World {
    pub h: Harness,
    pub admin: Uuid,
    pub binh: Uuid,
    pub dung: Uuid,
    pub an: Uuid,
    pub chi: Uuid,
    pub staff: Uuid,
    pub venue: Uuid,
    pub a1: Uuid,
    pub a2: Uuid,
}

pub fn vn(hhmm: &str) -> String {
    format!("2026-11-20T{hhmm}:00+07:00")
}

pub async fn world() -> TestResult<World> {
    let h = Harness::new(at(&vn("10:00"))?).await?;
    let admin = h.user("admin", "0900000000", "ADMIN", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let dung = h.user("Dũng", "0912345679", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let chi = h.user("Chi", "0901234568", "USER", None).await?;
    let venue = h.venue(binh, "Cầu lông A", "0911111111", 360, 1380).await?;
    h.venue(dung, "Cầu lông B", "0922222222", 360, 1380).await?;
    let staff = h
        .user("Nhân viên", "0901234569", "STAFF", Some(venue))
        .await?;
    let a1 = h.court(venue, "Sân 1", 80_000, 120_000).await?;
    let a2 = h.court(venue, "Sân 2", 80_000, 120_000).await?;
    Ok(World {
        h,
        admin,
        binh,
        dung,
        an,
        chi,
        staff,
        venue,
        a1,
        a2,
    })
}

impl World {
    pub fn set_time(&self, hhmm: &str) -> TestResult {
        self.h.clock.set(at(&vn(hhmm))?);
        Ok(())
    }

    pub fn slot(&self, court: Uuid, start: &str, end: &str) -> Value {
        json!({ "courtId": court, "startAt": vn(start), "endAt": vn(end) })
    }

    pub async fn post(&self, path: &str, who: Uuid, body: Value) -> TestResult<Reply> {
        self.h.call("POST", path, Some(who), Some(body)).await
    }

    pub async fn get(&self, path: &str, who: Uuid) -> TestResult<Reply> {
        self.h.call("GET", path, Some(who), None).await
    }

    pub async fn ask(&self, who: Uuid, start: &str, end: &str) -> TestResult<Reply> {
        self.post("/api/bookings", who, self.slot(self.a1, start, end))
            .await
    }

    pub async fn asked(&self, who: Uuid, start: &str, end: &str) -> TestResult<String> {
        let reply = self.ask(who, start, end).await?;
        Ok(reply.body["id"].as_str().ok_or("no id")?.to_owned())
    }

    pub async fn enter(&self, who: Uuid, start: &str, end: &str) -> TestResult<Reply> {
        self.post("/api/owner/bookings", who, self.slot(self.a1, start, end))
            .await
    }

    pub async fn act(&self, who: Uuid, id: &str, action: &str) -> TestResult<Reply> {
        let path = format!("/api/owner/bookings/{id}/{action}");
        self.h.call("POST", &path, Some(who), None).await
    }

    pub async fn status(&self, id: &str) -> TestResult<String> {
        Ok(
            sqlx::query_scalar(r#"SELECT status::text FROM "Booking" WHERE id = $1::text::uuid"#)
                .bind(id)
                .fetch_one(&self.h.pool)
                .await?,
        )
    }

    pub async fn add_match(&self, booking: &str, player: Uuid) -> TestResult<Uuid> {
        let id = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", "joinedCount")
               VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, 'BADMINTON'::"Sport", 4, 30000, 1)"#,
        )
        .bind(id.to_string())
        .bind(booking)
        .bind(self.an.to_string())
        .execute(&self.h.pool)
        .await?;
        sqlx::query(
            r#"INSERT INTO "MatchPlayer" ("matchId", "userId", status, "joinedAt")
               VALUES ($1::text::uuid, $2::text::uuid, 'ACTIVE'::"MatchPlayerStatus", now())"#,
        )
        .bind(id.to_string())
        .bind(player.to_string())
        .execute(&self.h.pool)
        .await?;
        Ok(id)
    }

    pub async fn match_status(&self, id: Uuid) -> TestResult<String> {
        Ok(
            sqlx::query_scalar(r#"SELECT status::text FROM "Match" WHERE id = $1::text::uuid"#)
                .bind(id.to_string())
                .fetch_one(&self.h.pool)
                .await?,
        )
    }

    pub async fn notifications(&self, who: Uuid) -> TestResult<Vec<String>> {
        Ok(sqlx::query_scalar(
            r#"SELECT type::text FROM "Notification" WHERE "userId" = $1::text::uuid ORDER BY id"#,
        )
        .bind(who.to_string())
        .fetch_all(&self.h.pool)
        .await?)
    }
}
