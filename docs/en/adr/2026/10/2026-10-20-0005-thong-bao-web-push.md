# 0005: Send Web Push from every API instance via trigger, LISTEN, and row claiming with pushedAt

Status: Accepted
Date: 2026-10-20

## Context

The intake requires notifications to go over Web Push (UC-14). The venue owner's phone must receive the notification within 30 seconds after the user submits a booking request. Brief F-014 describes the full requirement.

The first version runs on Cloud Run with at most 2 instances, connected directly to Cloud SQL `db-f1-micro` (at most 25 connections). Bookings and matches write `Notification` rows (F-013). Brief F-014 does not allow editing those two modules. By default, Cloud Run throttles an instance's CPU when no request is running. Push sending runs right after the API responds, so it runs on throttled CPU.

## Options

1. **Send inside the data-writing request itself.** Each place that creates a `Notification` calls the sender before responding. CPU is always allocated, so no Cloud Run configuration change is needed. Risks: bookings and matches must be edited, and a slow push slows down the user's request.
2. **A `pg_notify` trigger, each instance runs `LISTEN push`, and the first instance to receive it claims the row with `UPDATE ... SET "pushedAt" = now WHERE "pushedAt" IS NULL RETURNING`.** No module outside `push` is edited. Same pattern as ADR 0004. Risks: sending runs after the response, so always-allocated CPU is needed. `NOTIFY` is not durable, so notifications created when no instance is listening will not be pushed.
3. **Cloud Pub/Sub or Cloud Tasks.** Durable queue with retries. Adds another service, IAM permissions, and cost for a system with at most 2 instances.

## Decision

Choose option 2.

- **(a) Send from every instance.** The F-014 migration creates trigger `Notification_notify_push`, which calls `pg_notify('push', id)` after `INSERT`. Each instance keeps one `LISTEN push` connection (`application_name` = `monsport-push`) and reconnects after 1 second. The instance that receives the event claims the row with the `UPDATE` statement above. Only the instance that gets a returned row sends, so two instances do not send duplicates. Cloud Pub/Sub was rejected because it adds infrastructure. Sending inside the request was rejected because it requires editing bookings and matches.
- **(b) Always-allocated CPU.** After merging step 2, set the `--no-cpu-throttling` flag on the Cloud Run service `monsport`. The command is in `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`. Cost: Cloud Run bills by instance uptime instead of only during requests. Reversible with `gcloud run services update monsport --region asia-southeast1 --cpu-throttling`. If the user does not accept the cost, replace it with option 1 in another brief (item 5 of "Open decisions" in `PROGRESS.md`).
- **(c) Database connections.** Each instance opens 4 types of connections:
  - The `PrismaService` pool (`PrismaPg`, `pg.Pool`). By default, this pool has at most 10 connections.
  - The `Database` pool in `apps/api/src/modules/health/database.ts`, at most 2 connections, for `/api/health`.
  - 1 `LISTEN lobby` connection (ADR 0004).
  - 1 `LISTEN push` connection.

  With the default Prisma pool, each instance uses at most 10+2+1+1 = 14. Two instances (`--max-instances=2`) use at most 28, exceeding the 25-connection limit of `db-f1-micro`. Before F-014, the number was 2 x (10+2+1) = 26, which also exceeded it. **Decision:** set `max: 6` for `PrismaPg` in `prisma.service.ts` (constant `POOL_MAX`). Each instance now uses at most 6+2+1+1 = 10 connections. Two instances use at most 20 out of 25, leaving a margin of 5. This margin matters because Cloud SQL reserves some connections for administration, and `prisma migrate deploy` at startup uses one more short-lived connection. The Prisma pool only fills during traffic spikes. When increasing `POOL_MAX`, recount with the formula above. If more connections are needed, share one `LISTEN` connection across both channels. When `RUST_ROUTES` is set, the Prisma pool has 3 connections, because Rust opens its own pools (ADR 0011, amendment of 2026-12-24).
- **(d) Best-effort delivery.** There is no durable queue. Two cases drop a push notification:
  - A row is created when no instance is listening (restart, connection dropped for 1 second). The row keeps `pushedAt` null, and the sender does not backfill on startup.
  - The process dies after claiming the row and before finishing the send. `pushedAt` already has a value, so no instance resends it.

  The in-app notification list remains complete in both cases. Invalid VAPID keys cause every send to fail before making a network call. Therefore, the sender checks the three values at startup. If keys are invalid, it turns Web Push off, does not open `LISTEN push`, and does not claim any row. Send errors do not fail the data-writing request. If the push service returns 404 or 410, the sender deletes the subscription. Other errors (500, timeout, invalid keys) keep the subscription and do not resend.

## Consequences

- The sender reads three variables `VAPID_PUBLIC_KEY`, `VAPID_PRIVATE_KEY`, `VAPID_SUBJECT` at startup. If one variable is missing, it does not open the `LISTEN push` connection and logs "Web Push is off" once. If all three variables are present but web-push rejects them, it logs "Web Push is off (invalid VAPID keys)" and does not open the connection either.
- The server calls endpoints submitted by users. Before each call, the sender rechecks `isAllowedPushEndpoint`. If the endpoint is no longer allowed, the row is deleted and no network call is made (blocks SSRF).
- Logs contain no endpoint, keys, or payload. The payload contains only the title, body (venue name, court name, time), and `notificationId`. It contains no user name or phone number (BR-20).
- Each push is sent with `urgency: 'high'` and a `TTL` of 3600 seconds. The timeout comes from `PUSH_TIMEOUT_MS` (default 10000).
- The VAPID private key lives in Secret Manager. Do not regenerate the key pair after users subscribe, because all existing subscriptions become invalid.
