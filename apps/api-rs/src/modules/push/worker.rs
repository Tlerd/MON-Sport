use std::sync::Arc;
use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgListener, PgPoolOptions};
use tokio::sync::watch;
use tokio::task::{JoinHandle, JoinSet};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::booking_time::from_unix_ms;
use crate::shared::convert::instant_ms;
use crate::shared::notification::{NotificationType, format_notification_content};
use crate::shared::push::{PushPayload, is_allowed_push_endpoint};

use super::sender::{PushSender, PushTarget, SendError};
use super::vapid::Vapid;

const RECONNECT_DELAY: Duration = Duration::from_secs(1);
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

pub fn push_timeout(raw: Option<&str>) -> Duration {
    raw.and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|ms| *ms > 0)
        .map_or(DEFAULT_TIMEOUT, Duration::from_millis)
}

pub struct PushWorker<S> {
    pub db: PgPool,
    pub clock: Arc<dyn Clock>,
    pub vapid: Arc<Vapid>,
    pub sender: S,
    pub timeout: Duration,
}

impl<S: PushSender> PushWorker<S> {
    pub async fn handle(&self, id: Uuid) {
        if self.try_handle(id).await.is_err() {
            eprintln!("Push handling failed (database)");
        }
    }

    async fn try_handle(&self, id: Uuid) -> Result<(), AppError> {
        let id = id.to_string();
        let claimed: Option<(String, NotificationType, String)> = sqlx::query_as(
            r#"UPDATE "Notification" SET "pushedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
               WHERE id = $1::text::uuid AND "pushedAt" IS NULL
               RETURNING "userId"::text, type, "bookingId"::text"#,
        )
        .bind(&id)
        .bind(instant_ms(self.clock.now())?)
        .fetch_optional(&self.db)
        .await?;
        let Some((user_id, kind, booking_id)) = claimed else {
            return Ok(());
        };
        let active: Option<bool> = sqlx::query_scalar(
            r#"SELECT "lockedAt" IS NULL AND "deletedAt" IS NULL FROM "User" WHERE id = $1::text::uuid"#,
        )
        .bind(&user_id)
        .fetch_optional(&self.db)
        .await?;
        if active != Some(true) {
            return Ok(());
        }
        let devices: Vec<(String, String, String, String)> = sqlx::query_as(
            r#"SELECT id::text, endpoint, p256dh, auth FROM "PushSubscription" WHERE "userId" = $1::text::uuid"#,
        )
        .bind(&user_id)
        .fetch_all(&self.db)
        .await?;
        if devices.is_empty() {
            return Ok(());
        }
        let Some(payload) = self.payload_for(id, kind, &booking_id).await? else {
            return Ok(());
        };
        let deliveries = devices.into_iter().map(|(id, endpoint, p256dh, auth)| {
            let target = PushTarget {
                endpoint,
                p256dh,
                auth,
            };
            self.deliver(id, target, &payload)
        });
        futures_util::future::join_all(deliveries).await;
        Ok(())
    }

    async fn payload_for(
        &self,
        id: String,
        kind: NotificationType,
        booking_id: &str,
    ) -> Result<Option<String>, AppError> {
        let booking: Option<(String, String, i64, i64)> = sqlx::query_as(
            r#"SELECT v.name, c.name,
                      (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint,
                      (EXTRACT(EPOCH FROM b."endAt") * 1000)::bigint
               FROM "Booking" b
               JOIN "Court" c ON c.id = b."courtId"
               JOIN "Venue" v ON v.id = c."venueId"
               WHERE b.id = $1::text::uuid"#,
        )
        .bind(booking_id)
        .fetch_optional(&self.db)
        .await?;
        Ok(booking.and_then(|(venue, court, start_ms, end_ms)| {
            let start = from_unix_ms(i128::from(start_ms))?;
            let end = from_unix_ms(i128::from(end_ms))?;
            let (title, body) = format_notification_content(kind, &venue, &court, start, end)?;
            serde_json::to_string(&PushPayload {
                title,
                body,
                notification_id: id,
            })
            .ok()
        }))
    }

    async fn remove(&self, id: &str) {
        let removed = sqlx::query(r#"DELETE FROM "PushSubscription" WHERE id = $1::text::uuid"#)
            .bind(id)
            .execute(&self.db)
            .await;
        if removed.is_err() {
            eprintln!("Push send failed (database)");
        }
    }

    async fn deliver(&self, id: String, target: PushTarget, payload: &str) {
        if !is_allowed_push_endpoint(&target.endpoint) {
            eprintln!("Push endpoint no longer allowed, device removed");
            return self.remove(&id).await;
        }
        let send = self
            .sender
            .send(&target, payload, &self.vapid, self.timeout);
        let answer = tokio::time::timeout(self.timeout, send)
            .await
            .unwrap_or(Err(SendError::Timeout));
        match answer {
            Ok(404 | 410) => self.remove(&id).await,
            Ok(status) if !(200..300).contains(&status) => {
                eprintln!("Push service answered {status}");
            }
            Ok(_) => {}
            Err(error) => eprintln!("Push send failed ({})", error.describe()),
        }
    }

    pub fn listen(
        self: Arc<Self>,
        options: PgConnectOptions,
        mut stop: watch::Receiver<bool>,
    ) -> JoinHandle<()> {
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(options.application_name("monsport-push"));
        tokio::spawn(async move {
            let mut running = JoinSet::new();
            while !*stop.borrow() {
                let relayed = tokio::select! {
                    _ = stop.wait_for(|stopping| *stopping) => break,
                    relayed = self.relay(&pool, &mut running) => relayed,
                };
                if relayed.is_err() {
                    eprintln!("Push listener lost, new try in 1000 ms");
                }
                tokio::select! {
                    _ = stop.wait_for(|stopping| *stopping) => break,
                    () = tokio::time::sleep(RECONNECT_DELAY) => {}
                }
            }
            pool.close().await;
            while running.join_next().await.is_some() {}
        })
    }

    async fn relay(
        self: &Arc<Self>,
        pool: &PgPool,
        running: &mut JoinSet<()>,
    ) -> Result<(), sqlx::Error> {
        let mut listener = PgListener::connect_with(pool).await?;
        listener.listen("push").await?;
        while let Some(notification) = listener.try_recv().await? {
            while running.try_join_next().is_some() {}
            if let Ok(id) = Uuid::parse_str(notification.payload()) {
                let worker = self.clone();
                running.spawn(async move { worker.handle(id).await });
            }
        }
        Ok(())
    }
}
