---
style: ste80
lang: en
---

# Rust Step 3: E2E Oracle Classification

Source: `main` a2e2346 (2026-12-08). This closes the first gap of section 10 of the [migration plan](2026-12-07-rust-migration-plan.md). Counts are `it(` lines per file.

Every suite except `health` and `lobby-stream-cap` boots `AppModule` in process. Two in-process uses are common to almost all suites and are NOT blockers:

- `overrideProvider(Clock)` + `clock.at = ...`: replace with a `clock` object in `apps/api/test/oracle-target.ts` whose setter also calls `POST /api/__test/clock` on Rust (`test-hooks` feature only).
- `app.get(PrismaService)` as `db`: used only for seed and DB assertions. Replace with a stand-alone Prisma client on the same `DATABASE_URL` when `ORACLE_BASE_URL` is set.
- `issueSession(id, clock.now())` cookies work over HTTP as long as Rust shares `SESSION_SECRET` and the byte-for-byte HMAC (step 6).

## A. HTTP oracle as is (27 suites, 311 tests)

Only Clock + Prisma fixtures. Switch through `oracle-target.ts`, no assertion rewrite.

| Suite | Tests | Rust step |
|---|---|---|
| health/health | 1 | 3 |
| venues/availability | 13 | 4 |
| auth/register, consent, sessions-revoke | 9, 8, 6 | 6 |
| venues/owner-venues, staff/staff, admin/accounts, admin/stats, admin/venues | 12, 8, 11, 16, 16 | 7 |
| notifications, finance | 10, 10 | 8 |
| bookings/bookings, cancel-bookings, phone-bookings, recurring-bookings, staff-access | 20, 22, 15, 7, 4 | 9 |
| matches/matches, approve-reject, join-leave, join-requests, ratings, lobby-stream-cap | 17, 9, 10, 9, 7, 2 | 10 |
| push/push | 19 | 12 |
| oauth/oauth, idor | 20, 14 | 13 |
| serve-web | 16 | 14 |

## B. HTTP oracle after a small test rewrite (6 suites, 111 tests)

| Suite | Tests | In-process call | Rewrite | Step |
|---|---|---|---|---|
| auth/throttle | 11 | `app.get(Passwords)` to hash seed passwords | hash with `@node-rs/argon2` in the test | 6 |
| access-tokens | 8 | `AccessTokensService.authenticate()` x9 | assert via a bearer call (e.g. `POST /api/mcp`) or the DB hash | 8 |
| matches/lobby-stream | 1 | two `AppModule` instances | start two Rust processes on two ports | 10 |
| auth/google-auth | 55 | `GOOGLE_OIDC_CONFIGURATION`, `GOOGLE_CONFIG`, `OTP_SENDER` overrides; `otpService.issue` x15, `consume` in tx x1, `verifyCode` spy x1 | mock OIDC issuer (`GOOGLE_OIDC_ISSUER`), eSMS mock (`ESMS_BASE_URL`), issue OTP through the HTTP route; port the tx-race and spy tests to `cargo test` (~3) | 11 |
| oauth/oauth-token | 27 | `AccessTokensService.create` x1, `vi.spyOn(BookingsService.request)` x1 | create the token through `POST /api/me/access-tokens`; port the spy test (1) | 13 |
| mcp/mcp-http | 9 | `AccessTokensService.create`; spies on `BookingsService`, `VenuesService`, `MatchPlayersService` x5 | create tokens over HTTP; replace "not called" spies with DB-unchanged assertions or port (~4) | 13 |

## C. Port to `cargo test` (3 suites, 45 tests)

| Suite | Tests | Why | Step |
|---|---|---|---|
| otp/otp | 14 | calls `OtpService.issue/consume` and `ThrottleService` directly, inside Prisma tx | 11 |
| push/sender | 15 | `PushService.handle()` / `idle()`, fake `PushSender`, `pg_stat_activity` probes | 12 |
| mcp/mcp | 16 | `McpService.createServer()` in process, 5 service spies | 13 |

## Effort impact

About 53 tests need a Rust port (45 in C + about 8 in B) on top of the 513 oracle runs. Steps 11, 12, 13 carry most of it; steps 3 to 10 need no port.

## Step 3 deliverables that follow from this

1. `apps/api/test/oracle-target.ts`: `http()`, `clock`, `db` switch on `ORACLE_BASE_URL`.
2. `apps/api-rs`: `POST /api/__test/clock` behind `#[cfg(feature = "test-hooks")]`; `Clock` trait in `modules/database`.
3. Migrate `health.e2e.test.ts` to `oracle-target.ts` as the first user. Other suites move in their own step.
