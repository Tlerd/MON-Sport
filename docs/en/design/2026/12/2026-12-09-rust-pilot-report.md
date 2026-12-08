---
style: ste80
lang: en
---

# Rust Pilot Report (Step 5 Gate)

Verdict: **Go**. The owner asked to continue the migration on 08/12/2026.

## Setup

- Date: 08/12/2026 (UTC).
- Service: temporary private Cloud Run service `monsport-rs-pilot`, region `asia-southeast1`, 512 MiB. It is deleted, with its image.
- Database: the live Cloud SQL instance, `db-f1-micro` (shared CPU).
- Code: `main` at `baec36c`. Rust pool 6, the same as the main NestJS pool.
- Endpoint: `GET /api/courts/:id/availability`.
- Order: Rust, NestJS, Rust again, with 10 minutes of rest before each run.
- Load: 300 requests in sequence, then 3 minutes at 60 concurrent requests.

A first run measured Rust directly after the NestJS load test. It gave a server median of 147 ms for Rust. That run is not used. A likely cause is a throttled shared-CPU database, but we did not prove it.

## Results

| Metric | NestJS | Rust, run 1 | Rust, run 2 |
|---|---|---|---|
| Server time per request, median | 13.3 ms | 13.5 ms | 12.7 ms |
| Client time, warm, p50 | 99 ms | 106 ms | 98 ms |
| Client time, warm, p95 | 111 ms | 119 ms | 111 ms |
| Throughput at 60 concurrent | 158 req/s | 157 req/s | 153 req/s |
| Client p95 at 60 concurrent | 1.06 s | 1.48 s | 1.26 s |
| Container startup | 8.7 s | 0.12 s | 0.13 s |
| Memory (512 MiB limit) | about 175 to 205 MiB | about 10 to 26 MiB | about 20 to 26 MiB |
| CPU peak | 0.40 | 0.36 | 0.28 |

All requests answered `200`.

## Gate

| Criterion | Target | Result |
|---|---|---|
| Idle and load memory | 64 MiB and 128 MiB at most | Pass |
| Cold start | 1.0 s at most | Pass |
| Availability, warm | 25 ms at most, not slower than NestJS | Pass on server time. Client p95 is equal in run 2 and 7 ms higher in run 1 |
| Image size | 80 MB at most | Not measured |
| `pnpm check` on Windows | 150 s at most | Not measured |
| Agent coding speed | 2 review rounds at most | Not recorded |

Rust is not faster on this endpoint, because the database sets the time. Rust is worse on p95 under load. The gain is memory and startup.

## Where the Time Goes

A probe measured 200 requests inside the server. Each request ran two queries, and SQLx pinged the connection before each one.

| Setting | Database time per request, median |
|---|---|
| SQLx default (`test_before_acquire` on) | about 12 ms |
| `test_before_acquire` off | about 5 ms |

## Next

1. Ping a connection only after a long idle time.
2. Read the availability data with one query.
3. Measure again.

Throughput stops near 155 req/s for both servers. We think the shared database CPU sets this limit. A larger database costs money, so it waits for real users.
