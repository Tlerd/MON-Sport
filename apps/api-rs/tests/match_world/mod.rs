#![allow(dead_code)]

use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

use super::booking_world::World;
use super::common::{Reply, TestResult};

impl World {
    pub async fn open_match(
        &self,
        host: Uuid,
        start: &str,
        end: &str,
        capacity: i32,
        join_mode: &str,
    ) -> TestResult<String> {
        let booking = self.asked(host, start, end).await?;
        let body = json!({ "bookingId": booking, "capacity": capacity, "pricePerSlot": 50_000, "joinMode": join_mode });
        let reply = self.post("/api/matches", host, body).await?;
        assert_eq!(reply.status, StatusCode::CREATED);
        Ok(reply.body["id"].as_str().ok_or("no id")?.to_owned())
    }

    pub async fn move_in(&self, who: Uuid, id: &str, action: &str) -> TestResult<Reply> {
        let path = format!("/api/matches/{id}/{action}");
        self.h.call("POST", &path, Some(who), None).await
    }

    pub async fn booking_of(&self, id: &str) -> TestResult<String> {
        Ok(
            sqlx::query_scalar(
                r#"SELECT "bookingId"::text FROM "Match" WHERE id = $1::text::uuid"#,
            )
            .bind(id)
            .fetch_one(&self.h.pool)
            .await?,
        )
    }
}
