---
style: ste80
lang: en
---

# Migration Plan: Move the MONSPORT Backend from NestJS to Rust

## Resumed (2026-12-24)

The owner resumed the full migration (`HUMAN_DECISIONS.md`, row 104). This section replaces "Scope change (2026-12-22)". Sections 1 to 10 are the plan again.

- Steps 1 to 9 are in the branch `feat/rust-full-migration`. Step 10 (`matches`) is next.
- The deploy lists the ported routes in `RUST_ROUTES`.
- Use Claude models only. This replaces the `agy` roles in the sections below. Push once, when the work is complete.
- The mobile build is off. The image has no mobile files, and CI runs no mobile flow.
- The connection split differs from the table in section 4. With routes in Rust, NestJS uses 3 main, 2 health, and 2 listeners. Rust uses 2 main and 1 health (ADR 0011).
- Before step 16, keep NestJS on a backup branch or tag.

## Scope change (2026-12-22)

The owner stopped the full migration on 2026-12-22 (`HUMAN_DECISIONS.md`, row 101). This section replaces every section below that conflicts with it. Sections 1 to 10 stay as the record of the old plan.

**Rule.** NestJS stays the backend. Move one endpoint to Rust only when all three statements are true:

1. A measurement shows that the endpoint is slow.
2. The measurement shows that server CPU or memory causes the delay, not the database or the network.
3. The owner approves that endpoint.

**Slow endpoints today: none meets the rule.** The only endpoint measurement is in `docs/en/design/2026/12/2026-12-09-rust-pilot-report.md`, for `GET /api/courts/:id/availability`:

| Metric | NestJS | Rust |
|---|---|---|
| Server time, median | 13.3 ms | 12.7 to 13.5 ms |
| Client p95 at 60 concurrent | 1.06 s | 1.26 to 1.48 s |
| Throughput | 158 req/s | 153 to 157 req/s |

The database sets the time on this endpoint. No other endpoint has a measurement.

**Not covered by a port.** NestJS starts in 8.7 s and Rust in 0.13 s. A partial port does not remove this delay, because NestJS stays the front process.

**State of the work.** The Rust code was removed from `main` on 2026-12-22 (`HUMAN_DECISIONS.md`, row 102). It stays on the branch `backup/rust-api-rs`. The live service runs NestJS only. Steps 8 to 16 are stopped.

## Goal

This plan moves the MONSPORT backend in `apps/api` from NestJS 12, Prisma 7, and Zod 4 to Rust. The web app (`apps/web`), the mobile PWA (`apps/mobile`), and the shared packages (`packages/shared`, `packages/client`) stay on TypeScript. The backend moves one module at a time beside NestJS on one PostgreSQL 18 database.

An audit of `apps/api` shows the real migration size. The hand-written source code in `apps/api/src` (excluding `apps/api/src/generated/`) has 6,336 lines across 15 modules and 5 top-level source files. The test suite has 12,089 lines across 44 test files (36 `.e2e.test.ts` files and 8 unit test files) with 513 test cases. The Prisma generated client in `apps/api/src/generated/prisma/` adds 30,703 generated lines, and `apps/api/prisma/` adds 1,867 lines.

> [!IMPORTANT]
> The Planner works in read-only mode. This document edits no repository file. Approve this plan and answer the open decisions in Section 9 before an agent opens the first pull request.

## 1. API Module Inventory

The backend exposes 79 HTTP endpoints across 13 routed modules, plus 2 internal modules (`database`, `otp`) and static file hosting (`apps/api/src/serve-web.ts`). `apps/api/src/setup-app.ts` sets the `/api` global prefix, excludes 2 `/.well-known/*` discovery routes, and sets `trust proxy` to `1`. `apps/api/src/security-headers.ts` sets `helmet` CSP, `Permissions-Policy`, and `denyFraming` for `/ket-noi-ai`.

### Module table

| Module (`apps/api/src/modules/`) | Src files / LOC | Test files / LOC | HTTP routes | DB tables (R/W) | Special features & external services | Risk |
|---|---|---|---|---|---|---|
| `health` | 3 / 54 | 1 / 27 | 1 (`GET /api/health`) | None (`SELECT 1`) | Separate `pg.Pool` (`max: 2`, 3 s timeout) | Low |
| `database` | 3 / 82 | 2 / 121 | 0 (global infra) | All tables | `pg.Pool` (`max: 6`), `-c TimeZone=UTC`, `retryOnDeadlock`, `conflictOnDeadlock`, `Clock` | High |
| `venues` | 6 / 184 | 2 / 367 | 5 (2 public, 3 owner/staff) | `Venue`, `Court`, `Booking` | `freeRanges` (`packages/shared/src/availability.ts`), `Venue FOR UPDATE`/`FOR SHARE`, `overlapWhere` | Low |
| `access-tokens` | 3 / 182 | 1 / 194 | 3 (`/api/me/access-tokens`) | `User`, `AccessToken` | `mst_` prefix, SHA-256 hash, `User FOR NO KEY UPDATE`, cap 5 active, 60 s `lastUsedAt` throttle | Low |
| `notifications` | 3 / 179 | 1 / 357 | 3 (`/api/notifications`) | `Notification`, `Booking`, `Court`, `Venue` | `formatNotificationContent` (`packages/shared/src/notification.ts`), trigger fires `NOTIFY push` | Low |
| `finance` | 3 / 268 | 1 / 337 | 1 (`GET /api/owner/venues/:id/financials`) | `Venue`, `Court`, `Booking`, `User` | VN (`+07:00`) day/week/month math, occupancy and returning-customer metrics | Low |
| `staff` | 3 / 163 | 1 / 421 | 3 (`/api/owner/.../staff`) | `Venue`, `User` | `@node-rs/argon2`, `Venue FOR SHARE`, owner `User FOR SHARE`, `sessionsValidFrom` | Medium |
| `admin` | 6 / 356 | 3 / 766 | 11 (`/api/admin/*`) | `User`, `Venue`, `Court`, `Booking`, `Match`, `MatchPlayer` | Owner lock cascades to staff, `Venue FOR UPDATE`, raw SQL weekly active users and avg confirm time | Medium |
| `auth` | 12 / 1,124 | 7 / 2,567 | 14 (5 core, 9 Google) | `User`, `AuthThrottle`, `PhoneOtp` | `@node-rs/argon2`, HMAC cookies (`session`, `google_*`), `openid-client` PKCE+nonce, `AuthThrottle` raw SQL | High |
| `otp` | 6 / 279 | 1 / 381 | 0 (global service) | `PhoneOtp`, `DevOtpOutbox`, `AuthThrottle` | HMAC OTP hash, atomic 60 s resend cooldown, eSMS HTTP API (10 s timeout), compensating rollback | High |
| `bookings` | 7 / 747 | 7 / 1,400 | 10 (3 user, 7 owner/staff) | `Venue`, `Court`, `Booking`, `Match`, `MatchPlayer`, `Notification`, `User` | Strict lock order (`Venue FOR SHARE` -> `Court FOR UPDATE`), `Booking_no_overlap` (`23P01`), lazy expire, recurring series | High |
| `matches` | 8 / 1,090 | 9 / 2,269 | 13 (2 public, 11 user/host) | `Venue`, `Court`, `Booking`, `Match`, `MatchPlayer`, `PlayerRating`, `Notification`, `User` | Dedicated `LISTEN lobby` client, SSE (`40` total / `4` per IP cap), raw SQL reputation agg, host-only phone PII | High |
| `push` | 5 / 433 | 2 / 844 | 3 (`/api/push/*`) | `PushSubscription`, `Notification`, `User`, `Booking`, `Court`, `Venue` | Dedicated `LISTEN push` client, atomic `pushedAt` claim, `web-push` VAPID, SSRF host allowlist, `xmax = 0` upsert | High |
| `oauth` | 9 / 738 | 2 / 937 | 9 (2 `/.well-known/*`, 7 `/api/*`) | `OAuthRequest`, `OAuthConnection`, `User`, `AuthThrottle` | RFC 9728/8414, CIMD HTTPS fetch (`redirect: error`, 10 KiB cap), PKCE S256, `mot_`/`mor_` tokens, 60 s refresh grace | High |
| `mcp` | 4 / 315 | 2 / 642 | 3 (`POST`/`GET`/`DELETE /api/mcp`) | Indirect via domain services | `@modelcontextprotocol/server` 2.4.0 stateless Streamable HTTP, 9 tools, `Origin` 403 block, RFC 9728 401 | High |

### Top-level files and cross-cutting suites

- `apps/api/src/main.ts` (17 lines): runs startup secret checks (`assertSessionSecret`, `assertOtpConfig`, `assertGoogleConfig`), mounts web and mobile static files, and listens on `PORT`.
- `apps/api/src/app.module.ts` (21 lines): wires all 15 modules.
- `apps/api/src/setup-app.ts` (15 lines): sets global `/api` prefix, excludes `/.well-known/*`, sets `trust proxy` to `1`, and turns on shutdown hooks.
- `apps/api/src/security-headers.ts` (49 lines): configures CSP, HSTS, `X-Frame-Options`, `Permissions-Policy`, and `denyFraming`.
- `apps/api/src/serve-web.ts` (40 lines) serves `MOBILE_DIST` at `/app/` and `WEB_DIST` at `/` with SPA fallback. `apps/api/src/serve-web.e2e.test.ts` (252 lines) tests headers (`SH-1` to `SH-5`).
- `apps/api/src/modules/idor.e2e.test.ts` (207 lines): tests 14 cross-user and cross-role authorization boundaries (`IDOR-1` to `IDOR-14`).
- `apps/api/prisma/` holds `schema.prisma` (360 lines), 18 migrations, `seed.ts`, `migration.test.ts`, and `seed.test.ts`. These files define 15 tables, 10 enums, `Booking_no_overlap`, 6 `CHECK` constraints, and 2 `NOTIFY` triggers (`Match_notify_lobby`, `Notification_notify_push`).

## 2. Target Rust Stack

The codebase uses PostgreSQL-specific SQL in almost every heavy module (`FOR UPDATE`, `FOR SHARE`, `FOR NO KEY UPDATE`, `EXCLUDE USING gist`, `xmax = 0`, `FILTER`, `LISTEN`/`NOTIFY`). Axum and SQLx fit these needs better than heavy ORM frameworks such as Diesel or SeaORM.

| Concern | Target crate / choice | Reason |
|---|---|---|
| Web framework | `axum` 0.8 + `tokio` + `tower-http` | Matches Express/NestJS routing cleanly. Supports native SSE, Tower middleware for security headers, static SPA serving (`ServeDir`), and typed extractors for `SessionUser` and `Role`. |
| Database access | `sqlx` 0.8 (`postgres`, `runtime-tokio`, `tls-rustls`, `uuid`, `time`, `macros`) | Checks SQL at compile time with offline `.sqlx/` cache (`SQLX_OFFLINE=true`). Handles raw locking queries, `PgListener` for `LISTEN`/`NOTIFY`, and `after_connect` (`SET TimeZone = 'UTC'`). |
| Connection pools | 2 `PgPool` + 2 `PgListener` | Matches the 10-connection per-instance budget of ADR 0005 (`db-f1-micro` allows 25 connections across 2 instances). Main pool `max=6`, health pool `max=2`, `lobby` listener `1`, `push` listener `1`. |
| UUID generation | `uuid` (`v7`, `serde`) | Prisma generates UUIDv7 in code (`@default(uuid(7))`), so the SQL migrations have no `DEFAULT` on primary keys. Rust generates `Uuid::now_v7()` on every insert. |
| Migrations ownership | Prisma during strangler, then `sqlx::migrate!` | Prisma keeps owning `apps/api/prisma/migrations/` and `_prisma_migrations` during coexistence. At cutover (Step 15), Rust takes over with `sqlx::migrate!`, an idempotent baseline step, and a Postgres advisory lock on startup. |
| Validation & errors | `serde` (`#[serde(deny_unknown_fields)]`) + domain validators | Matches Zod `.strict()` rejection of unknown fields. A single `AppError` type returns `{ "message": "...", "retryAfter"?: <seconds> }` (`packages/client/src/api.ts`) with exact Vietnamese messages. |
| OpenAPI | `utoipa` (derive macros on DTOs) | Exports `openapi.json` during tests with zero runtime cost. Supports automated schema checks against `packages/shared`. |
| Auth, cookies & crypto | `argon2`, `hmac`, `sha2`, `subtle`, `base64`, `rand` | `argon2` verifies existing `@node-rs/argon2` PHC hashes without password resets. `hmac` + `sha2` + `subtle` match `apps/api/src/modules/auth/session.ts` byte-for-byte, so active cookies stay valid. |
| Google OIDC & HTTP | `reqwest` (`rustls-tls`) + `jsonwebtoken` (or `openidconnect`) | Uses pure Rust TLS (`rustls`), so the container does not need OpenSSL. Enforces `redirect::Policy::none()`, 5 s timeout, and 10 KiB body cap for OAuth CIMD (`apps/api/src/modules/oauth/client-metadata.fetcher.ts`). |
| SSE | `axum::response::Sse` + `tokio::sync::broadcast` + `sqlx::postgres::PgListener` | Mirrors `apps/api/src/modules/matches/lobby-events.service.ts`. Keeps 1 s reconnect, 25 s pings (`retry: 3000`), and `40`/`4` instance/IP caps returning HTTP 200 with `retry: 30000`. |
| Web Push | `web-push` (or `web-push-native`) + `sqlx::postgres::PgListener` | Mirrors `apps/api/src/modules/push/push.service.ts`. Uses `application_name=monsport-push`, atomic `pushedAt` claims, SSRF allowlist recheck, and graceful in-flight drain on shutdown. |
| MCP server | `rmcp` (stateless Streamable HTTP) or thin JSON-RPC 2.0 handler | `apps/api/src/modules/mcp/` uses stateless JSON responses (`sessionIdGenerator: undefined`, `enableJsonResponse: true`) for 9 tools. Use `rmcp` if it supports MCP 2026-07-28 `structuredContent` in stateless JSON mode. Otherwise, write a typed JSON-RPC 2.0 dispatcher (~180 lines) over Axum. |
| Test framework | `cargo test` (`tokio::test` + `tower::ServiceExt::oneshot`) + Vitest HTTP oracle | Native Rust tests verify every AC locally and in CI. Existing Vitest `.e2e.test.ts` suites run over HTTP as a black-box oracle during migration. |

> [!NOTE]
> The Windows machine already has `rustc 1.100.0`, `cargo 1.100.0`, and `rustup` in `C:\Users\nguye\.cargo\bin`. `sqlx-cli` is not installed yet (`cargo install sqlx-cli --no-default-features --features postgres`).

## 3. API Contract Plan

`packages/shared` has 38 TypeScript files (3,712 lines) across 17 domain modules. It does not hold schemas only. It also holds pure business rules (`booking-time.ts`, `availability.ts`, `common-passwords.ts`, `notification.ts`, `push.ts`, `oauth.ts`, `legal/`) imported by 59 files in `apps/web`, 40 files in `apps/mobile`, and 12 files in `packages/client`.

### Contract strategy (zero breaking changes for web and mobile)

Keep `packages/shared` (Zod 4) as the single contract source for `apps/web`, `apps/mobile`, and `packages/client` during the whole migration. Do not change frontend imports or `packages/client/src/api.ts`.

Prevent Rust and Zod drift with three automated checks in `harness/contract-parity/`:

1. **JSON Schema parity**: Export JSON Schemas from every request and response schema in `packages/shared/src/` via Zod 4 native `z.toJSONSchema()`. Export OpenAPI schemas from Rust `utoipa` DTOs in a Rust test. A Vitest harness test compares property names, required fields, nullable flags, and enum values between both sides.
2. **Golden domain test vectors**: Export JSON fixtures from `packages/shared` for `booking-time.ts`, `availability.ts`, `common-passwords.ts`, `notification.ts`, and `push.ts`. Rust unit tests load these files and verify exact outputs and Vietnamese strings.
3. **Wire validation in e2e tests**: Each black-box oracle test parses the Rust HTTP response with the real `@monsport/shared` Zod schema.

> [!TIP]
> After NestJS removal (Phase 4), keep `packages/shared` hand-written with the parity check. Another option generates `packages/shared/src/generated/` from Rust `utoipa` OpenAPI output while keeping UI and legal helpers in TypeScript.

## 4. Strangler Architecture, Pilot Module, and Go/No-Go Criteria

### Strangler topology on one database and one Cloud Run service

Run the Rust binary (`apps/api-rs`, port `3001`) beside NestJS (`apps/api`, port `3000` locally or `PORT=8080` in Cloud Run) against the same PostgreSQL 18 database. NestJS stays the front listener during Steps 3 to 13 and forwards migrated path prefixes to `http://127.0.0.1:3001` through a small Express proxy middleware (`apps/api/src/rust-proxy.ts`).

```mermaid
flowchart LR
  Client["Browser / Mobile PWA / MCP"] --> Nest["NestJS Edge (PORT 8080)"]
  Nest -->|"Unmigrated routes + static SPA"| NestMod["NestJS Modules"]
  Nest -->|"Migrated routes (RUST_ROUTES)"| Rust["Rust Axum (127.0.0.1:3001)"]
  NestMod --> DB[("Cloud SQL Postgres 18 (max 25 conns)")]
  Rust --> DB
```
Figure 1. Strangler routing on one Cloud Run service and one PostgreSQL database.

This layout gives three benefits:

- **Zero risk to static serving and ZAP headers**: `apps/api/src/serve-web.ts` and `apps/api/src/security-headers.ts` stay untouched until Step 14.
- **Instant rollback switch**: Setting `RUST_ROUTES=` (empty) routes all traffic back to NestJS without a code rollback.
- **Strict Cloud SQL connection budget**: `db-f1-micro` allows 25 connections across `--max-instances=2` (10 per instance, 5 margin, per ADR 0005). During coexistence, split `POOL_MAX` across both processes so their sum never exceeds 10 per instance:

| Phase | NestJS main | NestJS health | NestJS LISTEN | Rust main | Rust health | Rust LISTEN | Total / instance |
|---|---|---|---|---|---|---|---|
| Baseline (today) | 6 | 2 | 2 (`lobby`, `push`) | 0 | 0 | 0 | 10 |
| Pilot (Steps 3–5) | 4 | 1 | 2 (`lobby`, `push`) | 2 | 1 | 0 | 10 |
| Mid migration (Steps 6–9) | 3 | 1 | 2 (`lobby`, `push`) | 3 | 1 | 0 | 10 |
| After `matches` + `push` (Steps 10–13) | 2 | 1 | 0 | 4 | 1 | 2 (`lobby`, `push`) | 10 |
| Rust-only cutover (Steps 14–16) | 0 | 0 | 0 | 6 | 2 | 2 (`lobby`, `push`) | 10 |

### First pilot module: `health` + public `venues`

Start the pilot with `health` (`GET /api/health`) and the public read endpoints of `venues` (`GET /api/venues` and `GET /api/courts/:id/availability`).

Why this pilot fits best:

- **Low blast radius**: All 3 endpoints are public and read-only. They touch no session cookies, no money, no personal data, and no write locks.
- **Real technical proof**: `health` proves the separate 2-connection pool and 3 s timeout (`apps/api/src/modules/health/database.ts`). `venues` proves SQLx queries across `Venue`, `Court`, and `Booking` with forced `-c TimeZone=UTC`. It also proves the `overlapWhere` 24 h bound and `freeRanges` (`packages/shared/src/availability.ts`).
- **Full toolchain proof**: The pilot tests Cargo in Windows `pnpm check`, `scripts/ac-check.mjs`, `scripts/gen-map.mjs`, and `osv-scanner`. It also verifies GitHub Actions caching and the Vitest oracle (`health.e2e.test.ts`, `availability.e2e.test.ts`).

### Measurable Go/No-Go criteria (Step 5 gate)

The coexistence container runs both Node and Rust. Measure standalone Rust metrics on a temporary private Cloud Run service (`monsport-rs-pilot`) and in CI Docker builds. Delete `monsport-rs-pilot` after the test. Proceed to Phase 2 only when all criteria pass:

| Metric | Current NestJS baseline | Go target (standalone Rust) | No-Go trigger |
|---|---|---|---|
| Idle memory (RSS) | ~180–240 MiB (`--memory=512Mi`) | `<= 64 MiB` | `> 128 MiB` |
| Load memory (60 concurrent reqs) | ~260–350 MiB | `<= 128 MiB` (fits `--memory=256Mi`) | `> 220 MiB` |
| Cold start to `200 /api/health` | ~3–6 s (Node + Prisma) | `<= 1.0 s` (excluding schema DDL) | `> 2.5 s` |
| `GET /api/courts/:id/availability` p95 | Measure baseline on Cloud Run | `<= 50%` of NestJS CPU time (or `<= 25 ms` warm) | Slower than NestJS |
| Standalone Docker image size | ~650–900 MB (`node:26-slim` + `node_modules`) | `<= 80 MB` (binary + web/mobile dist) | `> 150 MB` |
| Incremental `pnpm check` on Windows | ~100 s (`scripts/check.mjs:45`) | `<= 150 s` (well below 480 s timeout) | `> 300 s` or frequent timeouts |
| Agent coding speed (Hydrogen + Neon) | ~13–17 min per step (`PROGRESS.md:32`) | `<= 2` review rounds and `<= 30 min` on pilot module | `> 3` fix-ladder rounds or repeated borrow/SQLx stalls |

## 5. Harness, CI, and Git Hook Changes

`pnpm check` (`scripts/check.mjs`) must stay the single verification command on Windows and in GitHub Actions.

### Local `pnpm check` (`scripts/check.mjs`) and `.githooks/pre-commit`

1. **Add Cargo steps** in `scripts/check.mjs` when `apps/api-rs/Cargo.toml` exists:
   - `rust-fmt`: `cargo fmt --manifest-path apps/api-rs/Cargo.toml --check`
   - `rust-clippy`: `cargo clippy --manifest-path apps/api-rs/Cargo.toml --all-targets -- -D warnings`
   - `rust-tests`: `cargo test --manifest-path apps/api-rs/Cargo.toml -- --test-threads=1`
2. **Share local Postgres config**: Pass `DATABASE_URL` using the same worktree-hashed database convention as `apps/api/test/database-url.ts` (`localhost:55432/monsport_test[_<hash>]`). `scripts/check.mjs:118-126` already starts local Postgres automatically.
3. **Keep Windows builds fast**: Add `target/` and `apps/api-rs/target/` to `.gitignore` so build files never dirty `computeStateKey` in `scripts/check-log.mjs`. Document Windows Defender exclusion for `apps/api-rs/target/` and optional `sccache` in `docs/en/van-hanh/2026/11/2026-11-02-known-issues.md` so incremental builds stay under the 8-minute `STEP_TIMEOUT_MS` (`scripts/check.mjs:46`).
4. **Keep `package.json` typecheck guard**: `scripts/check.mjs:172-181` checks every `apps/*/package.json` for a `typecheck` script. Because `apps/api-rs` has no `package.json`, it passes that check without a fake package file while `cargo clippy` checks Rust types.
5. **Git hook**: `.githooks/pre-commit` calls `node scripts/check.mjs --pre-commit` and needs no change. The 30-minute pass cache (`scripts/check-log.mjs`) continues to work because `git ls-files` tracks `.rs`, `Cargo.toml`, and `Cargo.lock`.
6. **Gitleaks**: `scripts/secret-scan.mjs` and `.gitleaks.toml` are language-agnostic and scan `.rs` and `Cargo.toml` with no change.

### Code rules, size rules, `@map.md`, boundaries, and `pr-gates`

- **`harness/source-size.test.mjs`**: Extend `SOURCE` (`L7-10`) to include `apps/api-rs/src/**/*.rs` (excluding `tests/` and `*_test.rs`), keeping the 300-line limit per source file.
- **`harness/rust-rules.test.mjs` (new)**: Enforce the Rust equivalents of `harness/code-rules.test.mjs`:
  - No `//` or `/*` comments in non-test `apps/api-rs/src/**/*.rs` files (allow only `// clippy:` if needed, prefer crate attributes).
  - Crate-level `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, unsafe_code)]` in `apps/api-rs/src/lib.rs` (checked by `cargo clippy -D warnings`).
  - No raw `"40P01"` or `"23P01"` string matching outside `apps/api-rs/src/modules/database/`.
- **`scripts/gen-map.mjs`**: Extend `git ls-files` filter (`L15`) to include `apps/api-rs/src/**/*.rs` and extract `pub (async )?(fn|struct|enum|trait|mod|const)` names so `@map.md` lists Rust files for agents.
- **`scripts/ac-check.mjs` (critical for `.github/workflows/pr-gates.yml`)**: Currently scans only `/\.test\.[cm]?[jt]sx?$/` (`L37`) for `it('AC-n...')` (`L18`). Extend it to scan `apps/api-rs/**/*.rs` for `fn ac_<n>[a-z]?_` (case-insensitive mapping of `ac_1` -> `AC-1`, `ac_1a` -> `AC-1a`) and add unit tests in `harness/ac-check.test.mjs`.
- **`harness/boundaries.test.mjs`**: Keep `depcruise` for JS/TS apps and packages. Add a Rust import check verifying that `apps/api-rs/src/modules/tournaments/` (if added) never imports `bookings` or `payments`, matching `.dependency-cruiser.cjs:38-45`.
- **`harness/check-migration.test.mjs`**: Unchanged during Steps 1 to 14 while Prisma owns migrations. In Step 15, point it at `apps/api-rs/migrations/*.sql` and keep all 6 SQL safety rules (`lock-timeout`, `transaction`, `expand-contract`, `not-valid`, `index-existing-table`, `backfill`).

### CI workflows and approval policy

- **`.github/workflows/ci.yml`**:
  - `check` job: Add pinned Rust toolchain setup and `Swatinem/rust-cache` (pinned by full commit SHA per `harness/actions-pinned.test.mjs`) before `pnpm check`.
  - `deps` job (`L85-93`): Add `--lockfile /src/apps/api-rs/Cargo.lock` to the `osv-scanner` command so Rust crate advisories fail CI just like `pnpm-lock.yaml`.
  - `image` job (`L127-193`): Keep Docker build, `/api/health`, `/`, `/app/`, OWASP ZAP 2.17.0 baseline (`.zap/rules.tsv`), and Chrome `verify-flow` (web + mobile). In Step 15, replace `pnpm --filter @monsport/api db:seed` (`L176`) with the Rust seed command inside the built image or binary.
- **`.github/approval-policy.json`**: Add `apps/api-rs/migrations/` and `apps/api-rs/src/modules/{bookings,matches,finance,auth,otp,oauth,access-tokens,staff,database,admin,mcp}/` to the `"rule-review"` rule, and add `apps/api-rs/Cargo.toml` to `"harness"` if desired. Remember `scripts/merge.mjs` reads this file from the base branch.
- **Antigravity (`agy`) sandbox note (`docs/en/van-hanh/2026/11/2026-11-02-known-issues.md:43-49`)**: The Windows terminal sandbox blocks `node.exe` and will likely block `cargo.exe` in `%USERPROFILE%\.cargo\bin`. Keep `agy` Hydrogen coders in file-only mode (`agent-workflow` skill line 16) while the Planner runs `pnpm check` and feeds compiler errors back.

## 6. Cloud Run Deploy Changes

### One Cloud Run service vs two services

Keep **one Cloud Run service (`monsport`)**, preserving ADR 0003 and ADR 0006.

Reasons against two Cloud Run services:

- `packages/client/src/api.ts:13` sends `credentials: 'same-origin'` session cookies, and `apps/api/src/security-headers.ts` sets `connect-src 'self'`.
- Splitting `/api` onto a second URL needs a Cloud Load Balancer (over the 10 USD budget in `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md:29`). The only other option is cross-origin `SameSite=None` cookies and CORS.
- Two services would also double the minimum database connection overhead on `db-f1-micro` (25 max connections).

### Dockerfile stages and image size

1. **Coexistence stage (Steps 3 to 13)**: Use a 3-stage `Dockerfile`. Stage 1 (`node:26-slim`) builds web, mobile, and NestJS. Stage 2 (`rust:1.100-slim-bookworm` + `cargo-chef`) builds `monsport-api`. Stage 3 (`node:26-slim`) runs `prisma migrate deploy`, starts `monsport-api` on `127.0.0.1:3001`, and execs `node dist/main.js` on `PORT=8080`. Keep `--memory=512Mi`, `--max-instances=2`, `--concurrency=60`, and `--no-cpu-throttling`.
2. **Final Rust-only stage (Step 15 onward)**:
   - Stage 1 (`node:26-slim`): builds only `apps/web/dist` and `apps/mobile/dist`.
   - Stage 2 (`rust:1.100-slim-bookworm` + `cargo-chef`): builds `monsport-api` (`--release --locked`, `rustls-tls`, `lto = "thin"`, `strip = true`).
   - Stage 3 (`debian:bookworm-slim` with `ca-certificates` and non-root user, or `gcr.io/distroless/cc-debian12:nonroot`): copies `monsport-api`, `migrations/`, `apps/web/dist`, and `apps/mobile/dist`.
   - Entrypoint runs `monsport-api migrate && exec monsport-api serve` (using a Postgres advisory lock during `migrate`, matching `Dockerfile:23-24`).
   - Expected image size drops from ~650–900 MB to **~45–75 MB**.
   - After live verification, lower `--memory=512Mi` to `--memory=256Mi` (optional cost win) while keeping `--concurrency=60`, `--max-instances=2`, `--no-cpu-throttling`, and `PUBLIC_ORIGIN` in `.github/workflows/deploy.yml`.

> [!WARNING]
> Cloud Build builds from `Dockerfile` on every deploy (`gcloud run deploy --source .` in `.github/workflows/deploy.yml:85-93`). A cold Rust release build can take 5 to 9 minutes and approach Cloud Build's default 10-minute timeout. Build and push the image in GitHub Actions (with Docker layer cache in Artifact Registry) if Cloud Build exceeds 7 minutes during the pilot.

## 7. Ordered Migration Steps (Branch, PR, Paths, and Oracle Tests)

### How existing e2e tests act as the behavior oracle

Most of the 36 `.e2e.test.ts` files boot NestJS in-process via `Test.createTestingModule`, override `Clock`, and call `supertest(app.getHttpServer())`. To reuse all 513 test cases without rewriting their assertions:

- Add a test helper (`apps/api/test/oracle-target.ts`) controlled by `ORACLE_BASE_URL` (for example `http://127.0.0.1:3001`). When set, `supertest` sends real HTTP requests to Rust instead of NestJS.
- Compile a test-only `POST /api/__test/clock` endpoint in `apps/api-rs` behind `#[cfg(feature = "test-hooks")]`. Release builds and Docker builds omit `test-hooks`, so the route cannot exist in production.
- Configure external test endpoints in `apps/api-rs` via env vars (`ESMS_BASE_URL`, `GOOGLE_OIDC_ISSUER`, `OAUTH_CIMD_ALLOW_HTTP`, `PUSH_TEST_SINK_URL`). Existing Vitest suites then point Rust at local mock HTTP servers.
- Each step must pass the existing Vitest e2e oracle against Rust. It must also pass native Rust `cargo test` `AC-n` tests so coverage stays intact after NestJS removal.

```mermaid
flowchart TD
  P0["Phase 0: Steps 1-3 (ADR, Harness, Scaffold)"] --> P1["Phase 1: Steps 4-5 (Pilot + Go/No-Go Gate)"]
  P1 -->|Go| P2["Phase 2: Steps 6-8 (Auth, Venues/Staff/Admin, Tokens/Notif/Finance)"]
  P1 -->|No-Go| Stop["Stop migration and remove apps/api-rs"]
  P2 --> P3["Phase 3: Steps 9-13 (Bookings, Matches+SSE, OTP+Google, Push, OAuth+MCP)"]
  P3 --> P4["Phase 4: Steps 14-16 (Static+Headers, Migrations+Docker, Retire NestJS)"]
```
Figure 2. Four migration phases with the Step 5 Go/No-Go gate.

### Step-by-step PR plan

Each step gets one branch (`feat/<issue>-<step>-<slug>` or `chore/<slug>`), one pull request, allowed paths in `## Allowed paths`, a Reviewer round (`agent-workflow` skill), and merge through `node scripts/merge.mjs <n>`. Steps marked **Heavy** also run the `rule-review` skill.

| Step | Branch | Review tier | Allowed paths | Scope & acceptance tests (AC-n oracle) |
|---|---|---|---|---|
| 1 | `docs/adr-0011-rust-backend` | Reviewer (touches `AGENTS.md`) | `docs/en/adr/2026/12/2026-12-07-0011-*.md`, `docs/en/adr/2026/10/2026-10-1[67]-000[23]-*.md`, `docs/vi/adr/2026/**`, `AGENTS.md`, `PROGRESS.md`, `HUMAN_DECISIONS.md` | Record ADR 0011 (target stack, strangler rules, connection budget, Go/No-Go gate). Add open decisions to `HUMAN_DECISIONS.md`. |
| 2 | `chore/rust-harness-ci` | Reviewer (`harness` policy) | `scripts/{check,ac-check,gen-map}.mjs`, `harness/{source-size,rust-rules,ac-check,boundaries}.test.mjs`, `AGENTS.md`, `.github/workflows/ci.yml`, `.github/approval-policy.json`, `REVIEW.md`, `.gitignore`, `docs/en/van-hanh/2026/11/2026-11-02-known-issues.md` | Wire Cargo fmt/clippy/test into `pnpm check`, extend `ac-check` for Rust `fn ac_*`, add Rust 300-line and no-comment rules, add `Cargo.lock` to `osv-scanner`. |
| 3 | `feat/<id>-3-rust-scaffold-health` | Heavy (`database`) | `apps/api-rs/**`, `apps/api/src/{rust-proxy.ts,main.ts}`, `apps/api/test/oracle-target.ts`, `@map.md`, `PROGRESS.md` | Scaffold Axum + SQLx workspace (`database` pool `max=6` + `TimeZone=UTC` + deadlock helpers, `health` pool `max=2`, `GET /api/health`, `test-hooks` clock, NestJS proxy). Oracle: `health.e2e.test.ts`, `prisma.service.test.ts`, `deadlock.test.ts`. |
| 4 | `feat/<id>-4-pilot-venues-public` | Reviewer | `apps/api-rs/src/modules/venues/**`, `apps/api-rs/src/shared/**`, `harness/contract-parity/**`, `apps/api/src/modules/venues/availability.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Build contract parity harness (Zod 4 `z.toJSONSchema()` + golden vectors). Implement `GET /api/venues` and `GET /api/courts/:id/availability` (`freeRanges` + VN time). Oracle: `availability.e2e.test.ts`. |
| 5 | `chore/rust-pilot-benchmark` | Reviewer | `Dockerfile`, `.github/workflows/deploy.yml`, `docs/en/design/<YYYY>/<MM>/<YYYY-MM-DD>-rust-pilot-report.md`, `docs/vi/design/<YYYY>/<MM>/<YYYY-MM-DD>-rust-pilot-report.md`, `PROGRESS.md` | Add coexistence `Dockerfile`, benchmark standalone Rust (`monsport-rs-pilot`) on Cloud Run and Windows `pnpm check`, record Go/No-Go table, wait for owner Go decision. |
| 6 | `feat/<id>-6-rust-auth-core` | Heavy + `security-auditor` | `apps/api-rs/src/modules/auth/**`, `apps/api/src/modules/auth/{register,consent,sessions-revoke,throttle}.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Port Argon2id, byte-for-byte `session` HMAC cookie, `SessionGuard`, `Roles`, `ThrottleService` (`AuthThrottle`), `register`, `login`, `logout`, `me`, `consent`. Oracle: 4 core auth e2e suites + `session.test.ts` + `throttle.test.ts`. |
| 7 | `feat/<id>-7-rust-venues-staff-admin` | Heavy + `db-engineer` | `apps/api-rs/src/modules/{venues,staff,admin}/**`, `apps/api/src/modules/{venues/owner-venues,staff/staff,admin/*}.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Port owner venue/court edits, `staff` module (`Venue`/`User FOR SHARE`), and `admin` module (owner lock cascade to staff, venue/court CRUD, raw SQL weekly stats). Oracle: 5 e2e suites. |
| 8 | `feat/<id>-8-rust-tokens-notif-finance` | Heavy | `apps/api-rs/src/modules/{access-tokens,notifications,finance}/**`, `apps/api/src/modules/{access-tokens,notifications,finance}/*.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Port `access-tokens` (`mst_`, cap 5), `notifications` (VN formatting), and `finance` (VN day/week/month aggregation). Oracle: 3 e2e suites. |
| 9 | `feat/<id>-9-rust-bookings` | Heavy + `db-engineer` | `apps/api-rs/src/modules/bookings/**`, `apps/api/src/modules/bookings/*.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Port all 10 booking routes, strict lock order (`Venue FOR SHARE` -> `Court FOR UPDATE`), `Booking_no_overlap` `23P01` -> 409, lazy expiration, recurring series, and tx notifications. Oracle: 5 booking e2e suites + 2 unit suites. |
| 10 | `feat/<id>-10-rust-matches-sse` | Heavy + `db-engineer` | `apps/api-rs/src/modules/matches/**`, `apps/api/src/modules/matches/*.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Port all 13 match routes, host-only phone PII guard, ratings, `PgListener` (`LISTEN lobby`), and SSE `40`/`4` caps (`retry: 3000`/`30000`). Oracle: all 7 match e2e suites including 2-instance `lobby-stream` and `lobby-stream-cap`. |
| 11 | `feat/<id>-11-rust-otp-google-auth` | Heavy + `security-auditor` | `apps/api-rs/src/modules/{otp,auth}/**`, `apps/api/src/modules/{otp/otp,auth/google-auth}.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Port `otp` (`PhoneOtp`, `DevOtpOutbox`, eSMS HTTP client, compensating rollback) and 9 Google OIDC/OTP routes (`google_*` cookies, PKCE + nonce). Oracle: `otp.e2e.test.ts`, `google-auth.e2e.test.ts`. |
| 12 | `feat/<id>-12-rust-push` | Heavy + `security-auditor` | `apps/api-rs/src/modules/push/**`, `apps/api/src/modules/push/*.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Port `push` routes, sorted-UUID `User FOR NO KEY UPDATE`, `xmax = 0` 201/200 upsert, `PgListener` (`LISTEN push`), atomic `pushedAt` claim, VAPID `web-push`, SSRF allowlist, graceful drain. Oracle: `push.e2e.test.ts`, `sender.e2e.test.ts`. |
| 13 | `feat/<id>-13-rust-oauth-mcp` | Heavy + `security-auditor` | `apps/api-rs/src/modules/{oauth,mcp}/**`, `apps/api/src/modules/{oauth/*,mcp/*,idor}.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Port `oauth` (`/.well-known/*`, CIMD fetcher, PKCE S256, `mot_`/`mor_`, 60 s refresh grace) and `mcp` (stateless Streamable HTTP, 9 tools, `Origin` 403). Oracle: 4 OAuth/MCP e2e suites + full `idor.e2e.test.ts` (`IDOR-1` to `IDOR-14`). |
| 14 | `feat/<id>-14-rust-edge-static-headers` | Heavy + `security-auditor` | `apps/api-rs/src/{serve_web.rs,security_headers.rs,main.rs}`, `apps/api/src/serve-web.e2e.test.ts`, `Dockerfile`, `@map.md`, `PROGRESS.md` | Move static SPA serving (`WEB_DIST`, `MOBILE_DIST`) and security headers (`CSP`, `Permissions-Policy`, `denyFraming`) to Rust. Rust takes `PORT=8080`. Oracle: `serve-web.e2e.test.ts` (`SH-1`..`SH-5`), ZAP baseline, local and CI `verify-flow` (web + mobile). |
| 15 | `feat/<id>-15-rust-migrations-seed` | Heavy + `db-engineer` | `apps/api-rs/{migrations/**,src/bin/seed.rs}`, `harness/check-migration.test.mjs`, `Dockerfile`, `.github/workflows/{ci,deploy}.yml`, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`, `PROGRESS.md` | Move migrations to `sqlx::migrate!` with idempotent baseline for existing 18 Prisma migrations, port `seed.ts` to Rust binary, and switch `Dockerfile` to Rust-only slim image (~45–75 MB). |
| 16 | `chore/retire-nestjs-api` | Reviewer | `apps/api/**` (remove from `main`), `package.json`, `pnpm-workspace.yaml`, `osv-scanner.toml`, `scripts/check.mjs`, `harness/{code-rules,boundaries}.test.mjs`, `AGENTS.md`, `PROGRESS.md`, `COMPLETED.md`, `docs/en/**`, `docs/vi/**`, `@map.md` | First put NestJS on the branch `archive/nestjs-api` with a tag (`HUMAN_DECISIONS.md` row 100). Then remove NestJS `apps/api` from `main`, remove Prisma/SWC/NestJS deps and OSV ignores, update `AGENTS.md`, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`, and run `pnpm docs:vi`. |

## 8. Required Changes to `AGENTS.md`, ADRs, and `PROGRESS.md`

### New ADR (`docs/en/adr/2026/12/2026-12-07-0011-rust-backend-axum-sqlx.md`)

Write ADR 0011 before Step 2 and link it from `docs/en/adr/2026/10/2026-10-16-0002-nguon-su-that-intake.md` (amending the line "NestJS ... Prisma 7" at `L27`) and `docs/en/adr/2026/10/2026-10-17-0003-google-cloud-run-cloud-sql.md` (amending `prisma migrate deploy` at `L19`). ADR 0011 records:

- Stack choice: Axum 0.8 + SQLx 0.8 + Tokio + `rustls` + `argon2` + `utoipa`.
- Contract ownership: `packages/shared` Zod 4 stays canonical for web and mobile, verified by `harness/contract-parity/`.
- Strangler topology: single Cloud Run service, shared Postgres 18, split `POOL_MAX` staying at `<= 10` connections per instance.
- Migration ownership transition: Prisma during Steps 1 to 14, `sqlx::migrate!` from Step 15 onward.
- Measurable Go/No-Go criteria for Step 5.

### `AGENTS.md` updates (Step 2 for coexistence, Step 16 for final cleanup)

- **Size**: `AGENTS.md` is at about 9,996 of 10,000 characters after step 1. Tighten existing lines in step 2 before you add the `apps/api-rs` lines.
- **Commands**: Update `pnpm dev:api` and `pnpm check` descriptions to note Cargo (`fmt`, `clippy`, `test`) alongside Vitest, TypeScript, `depcruise`, and `gitleaks`.
- **Layout**: Add `apps/api-rs/src/modules/<name>/` during coexistence (and replace `apps/api/src/modules/<name>/` in Step 16).
- **Code rules**: Extend the comment rule, deadlock helper path (`apps/api-rs/src/modules/database/`), and 300-line limit to `.rs` files. Add Rust lint rules (`unwrap_used`, `expect_used`, `unsafe_code`).
- **Agent roles**: Note that the `agy` Windows sandbox may block `cargo.exe`. Keep `agy` coders file-only while the Planner runs `pnpm check`.

### `PROGRESS.md` and `HUMAN_DECISIONS.md` updates

- **`PROGRESS.md`**:
  - Under "Decisions settled", add a note linking ADR 0011 once approved.
  - Under "Next step for agents", place the active Rust migration step (or note its priority relative to legal brief F-045 and deferred mobile lows).
  - After Step 5, record the measured pilot Go/No-Go numbers.
  - After Step 16, move the migration record to `COMPLETED.md`.
- **`HUMAN_DECISIONS.md`**: Add rows for the open owner decisions in Section 9 (starting at row 93) with their defaults, and never delete existing rows.

## 9. Risks, Open Owner Decisions, and Rough Effort

### Key risks and mitigations

| Risk | Impact | Likelihood | Mitigation |
|---|---|---|---|
| `db-f1-micro` connection exhaustion (25 max across 2 instances) during coexistence | Production 503s on Cloud Run | High | Enforce explicit split `POOL_MAX` table (Section 4) so NestJS + Rust total never exceeds 10 connections per instance. |
| Windows Defender + Rust cold compile exceeds `STEP_TIMEOUT_MS` (8 min) in `scripts/check.mjs:46` | `pnpm check` timeouts block agents | High | Document Defender exclusion for `apps/api-rs/target/`, use `sccache` optionally, and run `cargo` incrementally. |
| `agy` Windows terminal sandbox blocks `cargo.exe` (`docs/en/van-hanh/2026/11/2026-11-02-known-issues.md:43-49`) | Coder cannot self-check compiler errors | High | Run `agy` coders in file-only mode (`agent-workflow` skill). Planner runs `pnpm check` and returns concise compiler errors. |
| Wire or Vietnamese message drift between Rust DTOs and `packages/shared` | Web, mobile, or `verify-flow` breaks | Medium | Enforce Zod 4 `z.toJSONSchema()` parity tests, golden domain vectors, and existing Vitest e2e oracle tests on every PR. |
| Deadlock or double-booking regression in `bookings` / `matches` | Corrupt bookings or `40P01` errors | Medium | Preserve exact `Venue FOR SHARE` -> `Court FOR UPDATE` -> `ORDER BY id FOR UPDATE` lock order, keep Neon + `db-engineer` + `rule-review`, and keep existing concurrency e2e tests. |
| `rmcp` crate lags MCP 2026-07-28 (`structuredContent`) or forces stateful sessions | Claude.ai connector breaks | Medium | Spike `rmcp` in Step 13 first. Fall back to a ~180-line typed JSON-RPC 2.0 Axum handler if `rmcp` lacks stateless `structuredContent`. |
| Prisma -> `sqlx::migrate!` table cutover on live `monsport-db` | Startup crash on deploy | Medium | Keep Prisma migrations through Step 14. In Step 15, test the idempotent baseline script against a cloned local Postgres 18 dump containing `_prisma_migrations` before merging. |
| Cloud Build 10-minute timeout on Rust release builds | Deploy fails on `main` | Medium | Use `cargo-chef` layer caching in `Dockerfile`. If Cloud Build exceeds 7 minutes in Step 5, switch `deploy.yml` to build in GitHub Actions with Artifact Registry cache. |
| Migration pauses legal launch tasks (`F-045` to `F-050`, `PROGRESS.md:23,28`) | Delays real user trial | Medium | Run Steps 1 to 5 (pilot) first, then let the owner decide priority against F-045 before Phase 2. |

### Open owner decisions (proposed for `HUMAN_DECISIONS.md`)

| # | Question | Default | Blocks |
|---|---|---|---|
| 93 | Priority order: run the Rust pilot (Steps 1–5) before legal brief F-045 (self-service account deletion), or finish F-045 first? | Finish F-045 first only if a real trial date is set. Otherwise, run Rust pilot Steps 1–5 now. | Start of Step 1 |
| 94 | Target folder name after NestJS retirement (Step 16): keep `apps/api-rs` or rename it back to `apps/api`? | Use `apps/api-rs` during coexistence, then rename to `apps/api` in Step 16 so all docs and scripts stay simple. | Step 16 |
| 95 | Post-cutover contract ownership: keep `packages/shared` hand-written with JSON Schema parity checks, or generate TS types from Rust `utoipa` OpenAPI? | Keep `packages/shared` hand-written with automated JSON Schema parity checks (`harness/contract-parity/`). | Optional after Step 16 |
| 96 | Cloud Run memory after Step 15 Rust-only cutover: lower `--memory=512Mi` to `--memory=256Mi`? | Lower to `--memory=256Mi` if Step 5 load test stays at `<= 128 MiB` RSS. | Step 15 |
| 97 | Allow a temporary private Cloud Run service (`monsport-rs-pilot`) during Step 5 to measure real standalone cold start and RAM? | Yes, deploy private (`--no-allow-unauthenticated`), measure, and delete in the same week. | Step 5 |

### Rough effort per step

Estimates assume the MONSPORT agent workflow (Planner + Hydrogen coder + Neon Reviewer + `pnpm check`), accounting for Rust compile times on Windows and 1 to 2 review rounds per PR.

| Phase | Steps | Rough effort (agent time) | Wall-clock sessions |
|---|---|---|---|
| Phase 0: ADR, harness, scaffold | Steps 1–3 | 4–6 hours | 3 PRs (1–2 days) |
| Phase 1: Pilot (`venues` public) + benchmark gate | Steps 4–5 | 4–6 hours | 2 PRs (1–2 days) |
| Phase 2: Core `auth`, `venues`/`staff`/`admin`, `tokens`/`notif`/`finance` | Steps 6–8 | 10–15 hours | 3 PRs (2–3 days) |
| Phase 3: `bookings`, `matches`+SSE, `otp`+Google, `push`, `oauth`+`mcp` | Steps 9–13 | 22–32 hours | 5 PRs (5–7 days) |
| Phase 4: Static/headers, migrations/seed/Docker, retire NestJS | Steps 14–16 | 8–12 hours | 3 PRs (2–3 days) |
| **Total** | **16 PRs** | **48–71 hours** | **~2 to 3 weeks** |

## Verification Plan

### Automated verification

- `pnpm check` passes on Windows and in CI on every PR (Vitest, TypeScript, `depcruise`, `gitleaks`, `@map.md`, `docs-vi`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test -- --test-threads=1`).
- `pr-gates.yml` (`scripts/scope.mjs`, `scripts/ac-check.mjs`, `scripts/docs-vi.mjs`) passes on every PR.
- `ORACLE_BASE_URL=http://127.0.0.1:3001 pnpm --filter @monsport/api exec vitest run <suite>` passes for every migrated module, covering all 513 existing test cases and `IDOR-1` to `IDOR-14`.
- CI `image` job builds the Docker container and verifies `/api/health`, `/`, and `/app/`. It also passes OWASP ZAP 2.17.0 (`.zap/rules.tsv`) and Chrome `verify-flow` for web and mobile.

### Manual verification (owner)

- Review and approve this plan and decisions 93 to 97.
- Review the Step 5 Go/No-Go benchmark report (`docs/en/design/<YYYY>/<MM>/<YYYY-MM-DD>-rust-pilot-report.md`) before authorizing Phase 2.
- Run `verify-flow` on the live Cloud Run service (`node .agents/skills/verify-flow/scripts/run.mjs --target live`) after Step 14 and Step 15 deploys (`HUMAN_DECISIONS.md`).
- Test Web Push (`UC-14`) on a real Android phone after Step 12.

## 10. Planner Review (2026-12-07)

The session model checked this plan against the code. The counts hold: 6,336 hand-written source lines, 36 e2e suites, and the next free `HUMAN_DECISIONS.md` row is 93. The review found these gaps. Fix them in Step 1 before the ADR.

| Severity | Section | Problem | Fix |
|---|---|---|---|
| High | 7 (oracle) | All 36 e2e suites boot NestJS in process. They call services directly about 20 times (`app.get(BookingsService)`, `PushService`, `OtpService`, `MatchPlayersService`) and replace providers (`Clock`, the SMS sender). An `ORACLE_BASE_URL` switch cannot send these calls over HTTP. | In Step 3, list each in-process call per suite. Mark each suite as "HTTP oracle" or "port to `cargo test`". Count the ported tests in the effort of each step. |
| High | 4 (go/no-go) | The NestJS baseline numbers (RAM, cold start, image size) are estimates, not measurements. A gate on estimates proves nothing. | Measure the NestJS baseline on Cloud Run in Step 5 before the Rust run. Use the same load script for both. |
| Medium | 6 (coexistence image) | One container runs two processes. If the Rust process stops, the NestJS proxy returns 502 and Cloud Run does not restart the container. | Start Rust as a child process of `main.ts`. Stop the container when the child exits. Add a health check that calls both. |
| Medium | 9 (effort) | 48 to 71 hours is optimistic for agents that cannot run `cargo` in the agy sandbox. Each compiler error costs one Planner round. | Use the Step 4 pilot time as the real rate. Recompute the total in the Step 5 report. |
| Low | 1 | The plan says 18 migrations in one place and 19 folders exist. | Count again in Step 15. |

Usage note: the owner's weekly Claude limit was at 90% on 2026-12-07. Run agy (Hydrogen coder, Neon Reviewer) for the heavy work. Keep the session model for the last review only.
