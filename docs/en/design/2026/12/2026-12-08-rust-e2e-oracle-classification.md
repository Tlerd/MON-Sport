---
style: ste80
lang: en
---

# Rust Step 3: E2E Oracle Classification

Source: `main` a2e2346 (2026-12-08). This closes the first gap of section 10 of the [migration plan](2026-12-07-rust-migration-plan.md). Counts are `it(` lines per file.

Every suite except `health` (when `ORACLE_BASE_URL` is set) and two blocks of `serve-web` boots `AppModule` in process. Two in-process uses are common to almost all suites and are NOT blockers:

- `overrideProvider(Clock)` + `clock.at = ...`: replace with `oracleClock` in `apps/api/test/oracle-target.ts`. Its `now()` reads the in-process value, and its awaited `set(at: Date | null)` updates it and calls `POST /api/__test/clock` on Rust (`test-hooks` feature only) when `ORACLE_BASE_URL` is set.
- `app.get(PrismaService)` as `db`: used only for seed and DB assertions. Replace with `oracleDb()`, which returns a stand-alone `PrismaClient` on `DATABASE_URL` built like `PrismaService`.
- `oracleHttp(app)` targets `ORACLE_BASE_URL` (treating empty string as unset) or `app.getHttpServer()`.
- `issueSession(id, oracleClock.now())` cookies work over HTTP as long as Rust shares `SESSION_SECRET` and the byte-for-byte HMAC (step 6).

## A. HTTP oracle as is (19 suites, 192 tests)

Only Clock + Prisma fixtures. Switch through `oracle-target.ts`, no assertion rewrite.

Suites marked with `*` call routes that belong to later steps (`auth/sessions-revoke` calls `/api/admin/*` of step 7; `notifications` calls `/api/bookings/*` of step 9 and `/api/matches/*` of step 10; `venues/owner-venues` calls `/api/bookings` of step 9; `finance` calls `PATCH /api/owner/bookings/:id/paid` of step 9; `admin/stats` calls `/api/matches/*` of step 10). Those suites run through the NestJS proxy (`RUST_ROUTES`) until those routes move to Rust.

| Suite | Tests | Rust step |
|---|---|---|
| health/health | 1 | 3 |
| auth/register, consent, sessions-revoke* | 9, 8, 6 | 6 |
| venues/owner-venues*, staff/staff, admin/accounts, admin/stats*, admin/venues | 12, 8, 11, 16, 16 | 7 |
| notifications*, finance* | 10, 10 | 8 |
| bookings/bookings, phone-bookings, recurring-bookings, staff-access | 20, 15, 7, 4 | 9 |
| matches/approve-reject, join-requests, ratings | 9, 9, 7 | 10 |
| idor | 14 | 13 |

## B. HTTP oracle after a small test rewrite (14 suites, 230 tests)

| Suite | Tests | In-process call | Rewrite | Step |
|---|---|---|---|---|
| venues/availability | 13 | constructs `AvailabilityController` directly (`AC-10`, 1 test) | keep 12 HTTP tests as is; keep or port the 1 controller query test to `cargo test` (1) | 4 |
| auth/throttle | 11 | `app.get(Passwords)` to hash seed passwords; `vi.spyOn(passwords, 'verify')` (`AC-1`) and `vi.spyOn(passwords, 'hash')` (`AC-6`) | hash with `@node-rs/argon2` in the test; port the 2 spy tests to `cargo test` (2) | 6 |
| access-tokens | 8 | `AccessTokensService.authenticate()` x9 | assert via a bearer call (e.g. `POST /api/mcp`) or the DB hash | 8 |
| matches/lobby-stream | 1 | two `AppModule` instances | start two Rust processes on two ports | 10 |
| matches/lobby-stream-cap | 2 | `app.listen(0)` + `http.get`, mutates `LOBBY_STREAM_MAX` and `LOBBY_STREAM_MAX_PER_IP` mid-test | point `http.get` at `ORACLE_BASE_URL`; start one Rust process per env config or port the mid-test cap test (~1) | 10 |
| auth/google-auth | 55 | `GOOGLE_OIDC_CONFIGURATION`, `GOOGLE_CONFIG`, `OTP_SENDER` overrides; `otpService.issue` x15, `consume` in tx x1, `verifyCode` spy x1 | mock OIDC issuer (`GOOGLE_OIDC_ISSUER`), eSMS mock (`ESMS_BASE_URL`), issue OTP through the HTTP route; port the tx-race and spy tests to `cargo test` (~3) | 11 |
| push/push | 19 | mutates `VAPID_*` env mid-test (3 tests in `AC-1`), `Logger.prototype` spy (`AC-4`) | pass `VAPID_*` to Rust env; restart Rust per env case or port the env-toggle and logger-redaction tests (~4) | 12 |
| oauth/oauth | 20 | sets `PUBLIC_ORIGIN` and `OAUTH_CIMD_HOSTS` env, `vi.spyOn(globalThis, 'fetch')` for CIMD | pass env to Rust; replace `fetchSpy` with a local HTTP CIMD server (`OAUTH_CIMD_ALLOW_HTTP`), port `redirect: 'error'` / signal check (~1) | 13 |
| oauth/oauth-token | 27 | `AccessTokensService.create` x1, `vi.spyOn(BookingsService.request)` x1 | create the token through `POST /api/me/access-tokens`; port the spy test (1) | 13 |
| mcp/mcp-http | 9 | `AccessTokensService.create`; spies on `BookingsService`, `VenuesService`, `MatchPlayersService` x5 | create tokens over HTTP; replace "not called" spies with DB-unchanged assertions or port (~4) | 13 |
| serve-web | 16 | synthetic `TestModule` (`PingController` at `/api/ping`), temp `WEB_DIST` / `MOBILE_DIST`, second `AppModule` without `MOBILE_DIST` | start Rust with `WEB_DIST` and `MOBILE_DIST`; use `/api/health` instead of `/api/ping` and a second Rust process for `AC-19`, or port (~1) | 14 |
| bookings/cancel-bookings | 22 | constructs `BookingsService` and `OwnerBookingsService` with mock Prisma (5 `AC-14` tests, "a transaction that Postgres ends") | keep 17 HTTP tests as is; port the 5 mock-Prisma tests to `cargo test` (5) | 9 |
| matches/matches | 17 | constructs `MatchesService` with mock Prisma (1 test, "a transaction that Postgres ends") | keep 16 HTTP tests as is; port the 1 mock-Prisma test (1) | 10 |
| matches/join-leave | 10 | constructs `MatchesService` and `MatchPlayersService` with mock Prisma (1 test) | keep 9 HTTP tests as is; port the 1 mock-Prisma test (1) | 10 |

## C. Port to `cargo test` (3 suites, 45 tests)

| Suite | Tests | Why | Step |
|---|---|---|---|
| otp/otp | 14 | calls `OtpService.issue/consume` and `ThrottleService` directly, inside Prisma tx | 11 |
| push/sender | 15 | `PushService.handle()` / `idle()`, fake `PushSender`, `pg_stat_activity` probes | 12 |
| mcp/mcp | 16 | `McpService.createServer()` in process, 5 service spies | 13 |

## Effort impact

About 70 tests need a Rust port: 45 in C and about 25 in B (these 25 are part of the 230 B tests, so they are not counted twice). The 467 e2e tests in 36 suites are 192 in A, 230 in B, and 45 in C (513 tests in total with the unit tests). Ports by step: 4 (1), 6 (2), 9 (5), 10 (3), 11 (17), 12 (19), 13 (22), 14 (1). Steps 11 to 13 carry most of it. Steps 3, 7, and 8 need no port.

## Step 3 deliverables that follow from this

1. `apps/api/test/oracle-target.ts`: `ORACLE_BASE_URL`, `oracleHttp(app)`, `oracleClock` (`now()`, awaited `set(at)`), and `oracleDb()`.
2. `apps/api-rs`: `POST /api/__test/clock` behind `#[cfg(feature = "test-hooks")]`; `Clock` trait in `modules/database`.
3. Migrate `health.e2e.test.ts` to `oracle-target.ts` (skip `AppModule` boot when `ORACLE_BASE_URL` is set). Other suites move in their own step.
