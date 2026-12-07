# 0004: Emit lobby events via PostgreSQL LISTEN/NOTIFY and SSE

Status: Accepted
Date: 2026-10-18

## Context

The intake requires the lobby to update automatically within 2 seconds via Server-Sent Events (SSE) when someone opens a match, joins a match, leaves a match, or when a match is canceled (UC-7, UC-8, BR-15, BR-16, BR-17).

The first version deploys on Cloud Run with at most 2 instances (`--max-instances=2`) connected directly to Cloud SQL PostgreSQL 18 over a Unix socket, without a transaction-mode connection pooler (`docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). A change can occur on instance A while a user viewing the lobby holds an SSE connection to instance B.

## Options

1. **Emit events in memory within each Node.js process (internal `EventEmitter` / RxJS `Subject`).** Simple, with no added migration. Risk: when Cloud Run runs 2 instances, a client connected to instance B does not receive events written by instance A.
2. **Use PostgreSQL `LISTEN`/`NOTIFY` with a trigger on the `Match` table.** The `Match_notify_lobby` trigger calls `pg_notify('lobby', NEW."id"::text)` after inserting a new row or changing `status` or `joinedCount`. Each API instance holds a dedicated `pg.Client` connection running `LISTEN lobby` and pushes a `match` event (`{"id":"<uuid>"}`) to the SSE clients of that instance.
3. **Add Redis Pub/Sub or Cloud Pub/Sub.** Independent of the database, but adds cloud services, cost, and network configuration for a system with at most 2 instances.

## Decision

Choose option 2. Reason: PostgreSQL `NOTIFY` emits only after the transaction commits and reaches every `LISTEN` session on both Cloud Run instances without adding infrastructure beyond the existing PostgreSQL.

## Consequences

- The migration of F-012 creates the `match_notify_lobby()` function and the `Match_notify_lobby` trigger on the `Match` table.
- Every change to `Match.status` or `Match.joinedCount` (opening a match, joining a match, leaving a match, canceling a match, venue owner rejecting/canceling a booking, or auto-expiring on read) automatically emits a notification after commit without each business function calling `emit`.
- Each API instance uses 1 extra PostgreSQL connection dedicated to `LISTEN lobby` (at most 2 connections across the entire service) and reconnects after 1 second if the connection drops.
- The notification payload contains only the match `id` (UUID, 36 bytes), with no phone number or personal data (BR-20). A client that receives an SSE event calls `GET /api/matches` again with its current filters.
