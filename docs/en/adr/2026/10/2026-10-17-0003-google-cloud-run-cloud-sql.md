---
style: ste80
lang: en
---

# ADR 0003: Run the preview on Google Cloud Run and Cloud SQL

Date: 2026-10-17. Status: accepted.

## Context

The user wants to put the app on Google Cloud to run a preview. Before this, `PROGRESS.md` listed Supabase as the host for production Postgres, and that was not final.

## Decision

- One Cloud Run service runs one image. The image serves both the API (`/api`) and the built web app. The session cookie therefore stays on the same origin, and CORS is not needed.
- Cloud SQL for PostgreSQL 18, Enterprise edition, smallest machine tier, region `asia-southeast1`.
- Secret Manager holds `DATABASE_URL` and `SESSION_SECRET`.
- The container runs `prisma migrate deploy` before it starts the server.
- ADR 0011 (2026-12-07) keeps this until step 15 of the Rust plan. Then the Rust migrate command runs in its place.
- CI builds the image and tests it against Postgres 18 on every pull request.

## Consequences

- Supabase is not needed. The open item on the Supabase Postgres version no longer applies.
- Cloud SQL bills by the hour, even when there are no requests. Cloud Run can scale to 0 instances.
- Moving to another provider needs a `Dockerfile` that runs elsewhere and a new connection string. The app code does not change.
- On each merge to `main`, GitHub Actions deploys to Cloud Run via Workload Identity Federation (added 2026-10-17).