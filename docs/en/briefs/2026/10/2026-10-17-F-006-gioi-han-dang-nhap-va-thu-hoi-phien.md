---
style: ste80
lang: en
---

# F-006: Limit login and registration attempts, block weak passwords, revoke sessions on unlock

Status: accepted
Source: `PROGRESS.md`, Next step 1 and 2 (17/10/2026). Intake, Quality section ("Bảo mật") and Permissions section (admin locks account). `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-24, BR-28. Brief F-003, "Risks and reviews" and "Assumptions" sections (attempt limit and common passwords list return before pilot launch). Brief F-004, risk R5 (`link-start` uses the same limit as login).

## Goal

The system blocks password guessers and bulk registrants, and an admin unlocks an account without reviving old sessions. Verify by logging in with a wrong password 11 times for one phone number: the 11th attempt receives 429 without the server hashing the password.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| CAPTCHA | Needs an external service and adds friction for mobile users. Pilot scale is 300 users | When logs show many blocks from multiple IPs |
| Check passwords against leaked password databases (for example Have I Been Pwned) | Sends part of the hash to an external service. Needs a personal data decision | When you decide to use that service |
| Revoke sessions on logout, and list active sessions | Sessions are HMAC cookies not stored in the DB. Needs a session table | Password change brief (BR-26 and verification flows) |
| Revoke sessions on password change | No password change flow exists yet | Password change brief. That brief sets `sessionsValidFrom` as done here |
| Rate-limit Google `link-start` route | F-004 is not accepted yet (open decision 7). Route does not exist yet | F-004. The route calls `consumeLogin` from this slice with the logged-in user's phone number |
| Limit total hashes across the whole system | `@node-rs/argon2` runs each hash in the libuv thread pool, default 4 threads. One instance hashes at most 4 passwords at once, about 76 MB | When real load exceeds pilot scale |
| Admin screen to view counters or unblock | Counters expire automatically after 15 minutes or 1 hour | When requested |

## Acceptance criteria

Shared data: each test recreates this data before running, and clears the `AuthThrottle` table. Tests change the time using a mutable `Clock`, like `bookings.e2e.test.ts`. Tests count `hash` and `verify` calls through the `Passwords` provider. Admin (`0900000000`). User "An" (`0901234567`, password `test-password`). Current time is 17/10/2026 10:00 `Asia/Ho_Chi_Minh`. Test requests set the IP using the `X-Forwarded-For` header. Requests without this header have IP `127.0.0.1`.

429 message: "Bạn đã thử quá nhiều lần. Hãy thử lại sau ít phút". Weak-password message: "Mật khẩu này quá dễ đoán. Hãy chọn mật khẩu khác".

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | An has no failed login attempts | Send 10 login requests in sequence for phone number `0901234567` with password `sai-mat-khau`, each from a different IP (`203.0.113.1` to `203.0.113.10`). Then send the 11th request from `203.0.113.11` with the correct password | The first 10 requests receive 401. The 11th request receives 429 with the 429 message and header `Retry-After` = `900`. No `session` cookie is set. `verify` runs exactly 10 times |
| AC-2 | Same as AC-1, after the 11th request | Current time is 10:15. An logs in with the correct password | 200 and `session` cookie |
| AC-3 | An has no failed login attempts | An logs in with a wrong password 9 times, then with the correct password 1 time, then with a wrong password 10 more times, each from a different IP | Every wrong attempt receives 401. The correct attempt receives 200. A successful login clears the counter for that phone number |
| AC-4 | IP `203.0.113.7` has sent no requests | That IP sends 30 login requests, each for a phone number with no account (`0911000000` to `0911000029`). Then that IP sends a login request for An with the correct password. Then IP `203.0.113.8` sends a login request for An with the correct password | The first 30 requests receive 401. An's request from `203.0.113.7` receives 429. The request from `203.0.113.8` receives 200 |
| AC-5 | An has no failed login attempts | 20 login requests for phone number `0901234567` with password `sai-mat-khau` are sent concurrently, each from a different IP | Exactly 10 requests receive 401. Exactly 10 requests receive 429 |
| AC-6 | IP `203.0.113.9` has never registered | That IP sends 20 registration requests, phone numbers `0902000000` to `0902000019`, password `san-cau-long-2026`. Then that IP sends the 21st request with phone number `0902000020`. Then IP `203.0.113.10` registers phone number `0902000020` | The first 20 requests receive 201. The 21st request receives 429 with header `Retry-After` = `3600`, and does not create account `0902000020`. `hash` runs exactly 20 times before the request from `203.0.113.10`. The request from `203.0.113.10` receives 201 |
| AC-7 | IP `203.0.113.7` has sent 30 login requests in the past 15 minutes | A login request for An with the correct password has header `X-Forwarded-For: 198.51.100.1, 203.0.113.7` | 429. The server trusts only the last address in the header, because Cloud Run appends the real IP at the end |
| AC-8 | IP `2001:db8:1:2::a` has sent 30 login requests in the past 15 minutes | IP `2001:db8:1:2::b` sends a login request for An with the correct password. Then IP `2001:db8:1:3::a` sends that request | The request from `2001:db8:1:2::b` receives 429, because both addresses are in the same `/64` block. The request from `2001:db8:1:3::a` receives 200 |
| AC-9 | Same as AC-1, after the 11th request | Read all rows of the `AuthThrottle` table | No column contains `0901234567` or `203.0.113.1` |
| AC-10 | Phone number `0901112233` has no account | An unauthenticated user registers phone number `0901112233` with passwords `matkhau123`, `PASSWORD123`, `12345678`, `aaaaaaaaaa`, `0901112233x` in turn | Each request receives 400 with the weak-password message. No new account is created |
| AC-11 | Admin is logged in | Admin creates a venue owner with phone number `0912345681` and password `matkhau123`, then with password `san-cau-long-2026` | The first attempt receives 400 with the weak-password message. The second attempt receives 201 |
| AC-12 | Account "Bình" (`0912345678`) has password `matkhau123` from before F-006 | Bình logs in with `matkhau123` | 200. The list applies only to new passwords |
| AC-13 | An logs in at 09:00 and has a `session` cookie | Admin locks An at 10:00 and unlocks at 10:05. Then An calls `GET /api/auth/me` with the old cookie at 10:06. Then An logs in at 10:06 and calls `GET /api/auth/me` with the new cookie | Unlock returns 200. An's `User.sessionsValidFrom` = 17/10/2026 10:05. The old cookie receives 401. The new cookie receives 200. A cookie created at exactly 10:05 receives 200. A cookie created at 10:04:59.999 receives 401 |
| AC-14 | An is not locked, `sessionsValidFrom` = null, An has a cookie from 09:00 | Admin unlocks An at 10:05. Then An calls `GET /api/auth/me` with the old cookie | Unlock returns 200. `sessionsValidFrom` stays null. The old cookie receives 200 |
| AC-15 | F-006 migration has run | An SQL statement inserts a `User` without `sessionsValidFrom` | The new row has `sessionsValidFrom` = null |
| AC-16 | An unauthenticated user opens the web app | The API returns 429 with the 429 message for login | The login form shows the 429 message |
| AC-17 | IP `203.0.113.7` has sent 30 login requests in the past 15 minutes | That IP sends a login request for An with password `sai-mat-khau` | 429. The `AuthThrottle` table has no `login-phone` row for phone number `0901234567`. An already-blocked IP does not increment the phone number counter |

## Contract

Zod in `packages/shared/src/` is the single source of truth.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `Messages.tooManyAttempts` | new | 429 message | — |
| `Messages.weakPassword` | new | Weak-password message | — |
| `isWeakPassword(password, phone)` | new | Password and phone number | `true` when the password (lowercased) is in `COMMON_PASSWORDS`, contains the phone number, or has only one repeated character |
| `COMMON_PASSWORDS` | new | Common passwords list, 8 characters or more, lowercase. Includes common Vietnamese passwords (for example `matkhau123`, `anhyeuem`) and the service name `monsport` | — |
| `RegisterRequest` | changed | Add check: when `isWeakPassword(password, phone)` fails, report the weak-password message on the `password` field | — |
| `CreateOwnerRequest` | changed | Same as `RegisterRequest` | — |
| `LoginRequest` | unchanged | Do not check the list, because old passwords still work | — |
| `POST /api/auth/login` | changed | — | Add 429 with the 429 message and header `Retry-After` (seconds until end of window) |
| `POST /api/auth/register` | changed | — | Add 400 with the weak-password message. Add 429 with the 429 message and header `Retry-After` |
| `POST /api/admin/owners` | changed | — | Add 400 with the weak-password message |
| `POST /api/admin/users/:id/unlock` | changed | — | When the account is locked: set `lockedAt` = null and `sessionsValidFrom` = now in one write. When the account is not locked: change nothing. Response is unchanged |
| `GET /api/auth/me` and all routes with `SessionGuard` | changed | — | 401 when the cookie was created before the account's `sessionsValidFrom` |

### Limits

| Counter | What it counts | Limit | Window | Cleared when |
|---|---|---|---|---|
| `login-phone` | Each valid login request (past Zod) for that phone number | 10 | 15 minutes | Login with correct password |
| `login-ip` | Each valid login request from that IP | 30 | 15 minutes | Window expires |
| `register-ip` | Each valid registration request from that IP | 20 | 1 hour | Window expires |

The (limit + 1)th request in the window receives 429. The server increments the counter before hashing or checking the password. Therefore, blocked requests do not run argon2.

Order in `POST /api/auth/login`:

1. Validate Zod.
2. Increment `login-ip`. When over limit, return 429 immediately. Do not increment `login-phone` (AC-17).
3. Increment `login-phone`. When over limit, return 429.
4. Check password. When correct, delete the `login-phone` row for that phone number with a `DELETE` by key.

Order in `POST /api/auth/register`: validate Zod (including weak password), increment `register-ip`, hash, create account.

`Retry-After` is the number of seconds until the end of the window of the counter that blocked the request: `ceil((windowStart + cửa sổ − bây giờ) / 1000)`.

Each counter is a fixed window. The first increment opens the window. The window expires when now ≥ `windowStart` + window. The counter gets the time from `Clock.now()` and passes that time into SQL as a parameter. SQL does not use Postgres `now()`.

One SQL statement both increments the counter and reopens an expired window. Therefore, two Cloud Run instances share one counter, and no counts are missed under concurrency. TypeScript computes `$cutoff` = now − window, and passes `$now` and `$cutoff` as two `timestamptz` parameters:

```sql
INSERT INTO "AuthThrottle" (key, count, "windowStart") VALUES ($key, 1, $now)
ON CONFLICT (key) DO UPDATE SET
  count = CASE WHEN "AuthThrottle"."windowStart" <= $cutoff THEN 1 ELSE LEAST("AuthThrottle".count + 1, 1000000) END,
  "windowStart" = CASE WHEN "AuthThrottle"."windowStart" <= $cutoff THEN $now ELSE "AuthThrottle"."windowStart" END
RETURNING count, "windowStart"
```

`hash` and `verify` from argon2 sit behind a `Passwords` provider in `apps/api/src/modules/auth/`. Tests count calls through this provider.

The IP is Express `req.ip` with `trust proxy` = 1: the last address of `X-Forwarded-For`. IPv4 addresses in `::ffff:a.b.c.d` form convert to `a.b.c.d`. IPv6 addresses use the `/64` block.

The counter key is `<tên bộ đếm>:<HMAC-SHA256 của số hoặc IP>`. The HMAC secret key is `HMAC-SHA256(SESSION_SECRET, "auth-throttle")`, different from the cookie signing key. The table does not store phone numbers or IPs in readable form.

### Sessions

The cookie holds the expiration time. Cookie creation time = expiration − 30 days. `readSession` returns `{ userId, issuedAt }`. The guard rejects a cookie when creation time < `sessionsValidFrom`. A cookie created at exactly `sessionsValidFrom` still works. The cookie format does not change, so existing sessions still work after deploy. Changing `SESSION_MS` later requires changing the cookie format, because creation time is computed from `SESSION_MS`.

## Data

| Table | Change | Migration step |
|---|---|---|
| `User` | new: `sessionsValidFrom` timestamptz(3), nullable. The server rejects cookies created before this time. Null means no limit | expand. Column is nullable, so existing sessions still work |
| `AuthThrottle` | new table: `key` varchar(100) primary key, `count` int, `windowStart` timestamptz(3). Index on `windowStart` | expand. New table, no old data |
| `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md` | add `User.sessionsValidFrom`, add `AuthThrottle` and its fields | — |
| `docs/en/requirements/2026/10/2026-10-16-business-rules.md` | add BR-30: the system limits login and registration attempts according to the "Limits" table. Add BR-31: new passwords must not be weak. Add BR-32: unlocking an account invalidates sessions created before the unlock time | — |

When a counter opens a new window, the server deletes rows with `windowStart` older than 1 day. A row older than 1 day is deleted the next time a counter opens a new window. The data dictionary records this sentence.

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract, schema, and session revocation: `Messages`, `COMMON_PASSWORDS`, `isWeakPassword`, checks in `RegisterRequest` and `CreateOwnerRequest`, `sessionsValidFrom` column, `AuthThrottle` table, guard and unlock route, BR-30 to BR-32, data dictionary. Change password `matkhau123` in old API tests and in `packages/shared/src/account.test.ts` to `san-cau-long-2026`. Web tests mock `fetch` and do not validate Zod, so do not change them. `PROGRESS.md`: Next step 2 done | `packages/shared/src/`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/` (new directory), `apps/api/prisma/migration.test.ts`, `apps/api/src/modules/auth/`, `apps/api/src/modules/admin/accounts.controller.ts`, `apps/api/src/modules/admin/accounts.e2e.test.ts`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `PROGRESS.md`, this brief file | Zod tests for AC-10. AC-11 to AC-15. `session.test.ts` for `readSession` |
| 2 | Attempt limits: `Passwords` provider, counter service, login, registration, `trust proxy`, clear `AuthThrottle` in e2e tests, 429 message on web, `PROGRESS.md`. After deploy: verify IP on the live service (see below table) | `apps/api/src/modules/auth/`, `apps/api/src/setup-app.ts`, `*.e2e.test.ts` files in `apps/api/src/modules/`, `apps/web/src/features/auth/`, `PROGRESS.md` | AC-1 to AC-9, AC-16, AC-17 |

After PR 2 deploys, verify IP on the live service. This step does not create any account:

1. From one machine, send 31 login requests to the live service. Each request uses a different phone number with no account (`0911999969` to `0911999999`) and a different fake `X-Forwarded-For` header.
2. Requests 1 to 30 must receive 401. Request 31 must receive 429. If request 31 receives 401, a fake header can spoof the IP. Open a fix before anything else.
3. Within those 15 minutes, send 1 login request with a new phone number with no account from another network, for example Cloud Shell. The result must be 401. If the result is 429, everyone shares one IP. Fix `trust proxy` before anything else.
4. Record the results in the pull request. Note that the machine's IP in step 1 is blocked from logging in for 15 minutes.

## Edit boundaries

- May edit: the paths in the Build order table, `pnpm-lock.yaml` when needed.
- Leave unchanged without approval: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, `apps/api/src/modules/bookings/` (except e2e test files), `apps/api/src/modules/database/`, `apps/api/src/modules/health/` (except e2e test files), merged migrations, `apps/api/prisma/seed.ts`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Schema: new column on `User`, new table `AuthThrottle` | PR 1 | Column is nullable. New table. AC-15 runs on real Postgres. Review in a fresh session |
| Concurrency: two instances and multiple concurrent requests increment one counter | PR 2 | One atomic upsert statement in Postgres. AC-5 sends 20 concurrent requests. Review in a fresh session |
| Security: spoof IP with `X-Forwarded-For` | PR 2 | `trust proxy` = 1 trusts only the last address, added by Cloud Run. AC-7. Verify on the live service after deploy. Review in a fresh session |
| Security: a proxy sits in front of Cloud Run, so everyone shares one IP | `trust proxy` | Currently no proxy exists: browsers call the `run.app` URL directly. Adding a load balancer, CDN, or Firebase Hosting requires changing `trust proxy` |
| Security: an attacker intentionally fails logins to block someone else's phone number for 15 minutes | `login-phone` | Accepted risk at pilot scale. The block lasts only 15 minutes. Recorded in Assumptions. An attacker can block admin login for 15 minutes at a time. Admins use an active session, because the limit applies only to login |
| Security: one IP blocks many phone numbers | `login-ip`, `login-phone` | An already-blocked IP does not increment `login-phone` (AC-17). One `/64` block can block at most 3 phone numbers per 15 minutes. An attacker with many `/64` blocks (for example a `/48`) can still block many numbers. Accepted risk at pilot scale. CAPTCHA returns if this happens |
| Security: an attacker rotates IPs continuously (many IPv6 addresses) | `login-ip`, `register-ip` | IPv6 is counted per `/64` block (AC-8). `login-phone` still limits guesses per phone number. The thread pool limits concurrent hashes |
| Personal data: the counter table stores phone numbers and IPs | `AuthThrottle` | The key is an HMAC, storing no readable phone numbers or IPs (AC-9). Rows older than 1 day are deleted. Review in a fresh session |
| Real users are blocked because they share an IP (venue Wi-Fi, carrier NAT) | `login-ip`, `register-ip` | The IP limit is higher than the phone number limit: 30 logins per 15 minutes, 20 registrations per hour |
| Stolen session revives after unlock | `SessionGuard` | `sessionsValidFrom` (AC-13). Review in a fresh session |
| Clocks of two instances drift by a few milliseconds | `sessionsValidFrom` | A cookie created on another instance right after unlock may be rejected. The user logs in again. Accepted risk |
| Everyone is logged out on deploy | Migration, guard | Column is nullable, and cookie format is unchanged (AC-14) |

## Assumptions

- The limits in the "Limits" table are a decision of this slice. The intake does not state numbers. NIST SP 800-63B allows at most 100 consecutive failed attempts for an account. This slice is stricter: 10 per 15 minutes.
- The `login-phone` counter counts all attempts, and a successful login clears it. Therefore, it counts consecutive failed attempts, and 20 concurrent requests cannot bypass the limit (AC-5).
- An attacker can block login for a phone number for 15 minutes. This is an accepted risk at pilot scale. The blocked user waits 15 minutes.
- Cloud Run appends exactly one address, the sender's IP, to the end of `X-Forwarded-For`. Google's documentation does not state this explicitly for Cloud Run. Therefore, PR 2 verifies it on the live service after deploy. The server uses `trust proxy` = 1. If a proxy is placed in front of Cloud Run later, this number must change.
- Counters are stored in Postgres, not Redis. Cloud Run runs at most 2 instances, so counters must be shared. Postgres already exists. Redis costs extra money and exceeds the 500,000 VND per month budget.
- This slice compiles its own common passwords list, about 200 passwords. The list contains the most common passwords worldwide and in Vietnam, 8 characters or more. This is not a leaked password database.
- `matkhau123` is a common password in Vietnam, so the list blocks it. F-003 tests use `matkhau123` for new accounts. PR 1 changes those tests to `san-cau-long-2026`. Brief F-003 stays unchanged, because it records what was delivered.
- Unlock sets `sessionsValidFrom` only when the account is locked. Clicking "Mở khóa" twice does not log the user out.
- Locking an account does not set `sessionsValidFrom`. The guard already rejects every session of a locked account.
- The e2e test clock changes only when the test changes it, so windows do not expire automatically during tests. Each e2e test clears the `AuthThrottle` table before running, because test files share one DB.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Do the numbers in the "Limits" table fit how venues use shared Wi-Fi? | You, after the first pilot week | no |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
