---
style: ste80
lang: en
---

# F-004: Sign in and sign up with Google, verify phone number with OTP

Status: accepted (scope), pending review. You requested this plan on 17/10/2026. On 23/10/2026 you accepted and expanded it: "accept F-004 (Add a proposal to send an OTP code to verify the phone number, whether signing in or signing up with Gmail the phone number must be verified or if signing in with Zalo then verify with Zalo)".

Source: intake UC-1 and Assumptions section (changed on 23/10/2026), Open items 5 and 6. `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-1. `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-20, BR-24, BR-26, BR-28, BR-29. Brief F-003.

Zalo sign-in is in a separate brief F-018. That brief reuses the OTP service of this brief, and sends codes via Zalo messages (ZNS), because the Zalo Social API does not return a phone number.

Agents code PR 1 to PR 3 when the Reviewer approves the brief. Tests mock Google and the OTP provider, so these PRs do not need real accounts. PR 4 enables the feature on live, and runs only after you finish the "Your tasks" items and choose a messaging provider.

## Goal

The user signs in or creates an account with a Google account. The first time, the user enters a phone number and an OTP code sent via SMS to that number. Verify by signing out, then clicking "Continue with Google" again: the app opens the same existing account and does not ask for OTP again.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Zalo sign-in | Needs a separate Zalo app and Official Account. Reuses OTP from this brief | Brief F-018 |
| Facebook, Apple sign-in | Not in intake | When you add it to intake |
| OTP for sign-up with phone number and password | Intake Open item 6 is waiting for you | When you answer Open item 6 |
| Sign in with OTP instead of password | You only requested OTP to verify the phone number | No plan |
| Remove phone number from account | Venue owners need the booker's phone number (UC-4, BR-20). Google does not return a phone number, so the user enters the number and verifies it with OTP | No plan |
| Auto-link by email or by phone number | See "Linking rules" | No plan |
| Read calendar, Drive, or other Google data | Only needs `openid`, `email`, `profile` scopes | No plan |
| Venue owners and admins create accounts with Google | Admin creates venue owner accounts (UC-10). Venue owners only link Google after signing in | No plan |
| Set password for Google-only accounts | Needs a password change flow (non-goal of F-003) | With the password change brief |

## Flow

The server runs the OpenID Connect authorization code flow. The browser does not see `client_secret` and does not see Google tokens.

1. The user clicks "Continue with Google". The browser opens `GET /api/auth/google/start`. When linking, a signed-in user sends `POST /api/auth/google/link-start` with their password (R5).
2. The server generates `state`, `nonce`, and `code_verifier` (PKCE, `S256`). The server stores these three values, `mode` (`login` or `link`), and `userId` (only when `mode` = `link`) in the `google_flow` cookie.
3. The `google_flow` cookie has httpOnly, `SameSite=Lax`, `Secure` in production, `Path=/api/auth/google`, and lives for 10 minutes. See "Cookie signing" for the signing key. The server redirects to `authorization_endpoint` with scope `openid email profile`.
4. Google calls back `GET /api/auth/google/callback`. The server compares `state` with the cookie, then deletes the cookie. When Google returns `error`, the server redirects to `/?google_error=<mã>`. The code is one of `access_denied`, `state`, `token`, `taken`, `session`, `locked`, `config`. Unknown codes become `unknown`.
5. The server exchanges `code` for `id_token` at `token_endpoint`. The server verifies the signature against `jwks_uri`, `iss` (`https://accounts.google.com` or `accounts.google.com`), `aud` = `GOOGLE_CLIENT_ID`, `exp`, and `nonce`.
6. The server follows "Linking rules" with `mode` read from the cookie, not from the session. Any error in the callback redirects to `/?google_error=<mã>`, and does not return JSON, because the callback is a browser page navigation.

The server reads the endpoints from the discovery document `https://accounts.google.com/.well-known/openid-configuration`. The server does not hardcode those endpoints. When Google is not configured, every `/api/auth/google/*` route returns 404.

## Cookie signing

Each cookie is signed with its own key: `HMAC-SHA256(SESSION_SECRET, "<tên cookie>")`. The payload of `google_flow` and `google_pending` is base64url-encoded JSON with a `typ` field equal to the cookie name. The server rejects cookies with a wrong `typ`. Therefore, a `google_pending` value placed in the `session` cookie cannot pass `readSession`. PR 2 updates `session.ts` so the `session` cookie also uses its own key.

## Linking rules

| # | Situation | What the server does |
|---|---|---|
| R1 | `mode` = `login`, and a `User` exists with `googleSub` = `sub` | Locked or deleted accounts receive `google_error=locked` (BR-28). When `phoneVerifiedAt` is not null: sign in to that account, replacing any existing session. When `phoneVerifiedAt` = null (a password account that linked Google in R5): do not create a session. The server sets the `google_verify` cookie (signed, 10 minutes, containing `userId` and `sub`) and redirects to `/?google=verify`. The user requests a code sent to the account's phone number (`purpose` `google_verify`), then enters the code. A valid code sets `phoneVerifiedAt` and creates a session |
| R2 | `mode` = `login`, and no `User` exists with that `sub` | Store `sub`, `email`, and `name` in the `google_pending` cookie (signed, 30 minutes, same flags as `google_flow`). The screen shows the "Complete registration" form: name, phone number, consent checkbox (BR-29) placed before the "Send code" button, code field |
| R3 | The "Complete registration" form submits a phone number with no account and a valid OTP code for that number (see "Phone number verification") | In one transaction: delete the code (O6), then create a `User` with role `USER`, with `googleSub`, `email`, `consentAt`, `phoneVerifiedAt`, and no password. A unique error rolls back both, so the code remains usable. Delete the `google_pending` cookie. Then sign in. A wrong or expired code returns 400 and creates no account |
| R4 | The "Complete registration" form submits a phone number that already has an account | 409 "This number already has an account. Please sign in with your password, then link Google". The server checks this before sending OTP, so it does not spend an SMS. Do not auto-link: the phone number may have changed owners |
| R5 | `mode` = `link` | The user already re-entered the correct password at `link-start`. The current session must match `userId` in the cookie, otherwise `google_error=session`. The server sets `sub` using `updateMany` with condition `googleSub` = null. If `sub` belongs to another account, or the account already has `googleSub`, return `google_error=taken`. Linking does not change `phoneVerifiedAt`, so the first Google sign-in goes through the verification step of R1 |
| R6 | The user clicks "Unlink Google" | Allowed when the account has a password. A Google-only account receives 400 "Please set a password before unlinking Google" |
| R7 | Google email matches another account's email | Do nothing. The server does not use email to identify accounts, because Google states email can change and is not unique. Only `sub` identifies the account |
| R8 | The user deletes their account (BR-26) | The server sets `googleSub`, `email`, and `phoneVerifiedAt` to null, and deletes `PhoneOtp` rows for that number, at the same time as replacing the name and phone number. That person can sign up again with Google. R8 is a required AC of the account deletion brief |

## Phone number verification

The server sends an OTP code to the number the user enters in the "Complete registration" form (`purpose` `google_signup`), or to the account's number in R1 (`purpose` `google_verify`). The OTP service lives in `apps/api/src/modules/otp/`, so brief F-018 can reuse it. Every check and write in O3, O4, and O6 is a single conditional SQL statement, not read-then-write.

| # | Rule |
|---|---|
| O1 | The code has 6 digits, generated with `crypto.randomInt`. The code lives for 5 minutes |
| O2 | The server only stores `HMAC-SHA256(khóa riêng "otp" từ SESSION_SECRET, phone + ":" + mã)`, never the code. The server does not write the code to logs |
| O3 | Each number has at most 1 active code per `purpose`. Resending replaces the old code, and is only allowed after 60 seconds. SQL statement: `INSERT ... ON CONFLICT ("phoneKey", purpose) DO UPDATE SET "codeHash" = EXCLUDED."codeHash", attempts = 0, "sentAt" = now, "expiresAt" = now + 5 phút WHERE "PhoneOtp"."sentAt" <= now - 60s RETURNING`. The server only calls `OtpSender.send` when that statement returns one row. If no row is returned, return 429 with `retryAfter` |
| O4 | Each code allows 5 wrong attempts. SQL statement: `UPDATE "PhoneOtp" SET attempts = attempts + 1 WHERE "phoneKey" = $1 AND purpose = $2 AND attempts < 5 AND "expiresAt" > now RETURNING "codeHash"`, then compare the code. If no row is returned, the code has expired or been invalidated. The 5th wrong attempt deletes the code. The user must request a new code |
| O5 | Rate limits in the `AuthThrottle` table, added to `LIMITS` in `throttle.service.ts`. Order on each `/otp` request: (1) count `otp-ip` (10 per hour) and `otp-sub` (5 per hour, by cookie `sub`) before any other check, including checking if the number already has an account; (2) in one transaction: upsert of O3, count `otp-phone` (5 per hour), then count the daily cap (O5b). If any of the three steps rejects, roll back the entire transaction, so the old code, old `sentAt`, and both counters remain unchanged. `ThrottleService.hit` accepts the transaction client. Lock order is always `PhoneOtp`, then `otp-phone`, then `otp-day`, and the transaction writes nothing else. Cleanup of old rows (O10 and `AuthThrottle` cleanup in `hit`) runs after commit, outside the transaction. `max` for `otp-day` comes from `OTP_DAILY_CAP`; (3) after commit, call `OtpSender.send`. Over the limit returns 429 with `retryAfter` in seconds, as in BR-30 |
| O5b | Each day (in `Asia/Ho_Chi_Minh`) the server sends at most `OTP_DAILY_CAP` messages, default 200. The counter is one `AuthThrottle` row with key `otp-day:<yyyy-mm-dd>` by Vietnam date, not a sliding window. Over the cap returns 503 "Cannot send code. Try again later" and logs warning `otp daily cap reached`, with no phone number in the log |
| O6 | A valid code can only be used once. The server deletes the code with `deleteMany` conditioned on `codeHash`, in the same transaction as creating or updating `User`. For two concurrent requests with the same code, only one succeeds. The other receives 400 "Code expired. Please request a new code" |
| O7 | A code is bound to `purpose` (`google_signup` or `google_verify`). A code for one purpose cannot be used for the other |
| O9 | `POST /api/auth/google/otp` with `purpose` `google_signup` requires `consent` = `true`, because the server sends the phone number to the messaging provider (BR-29). If missing, return 400 and do not send |
| O10 | The server cleans up expired codes like `AuthThrottle`: when writing a new code, the server deletes rows with `expiresAt` older than 1 day. No separate job is needed |
| O8 | Messaging provider error returns 503 "Cannot send code. Try again later". In one transaction, the server deletes the new code with `DELETE ... WHERE "phoneKey" = $1 AND purpose = $2 AND "codeHash" = <mã mới>`, and subtracts 1 from `otp-phone` and `otp-day`, because the message was not sent. The old code was already replaced in step (2) of O5, so the user requests a new code |
| O11 | For `purpose` `google_verify`, `/otp` and `/verify` re-check the account. `/verify` uses one statement: `UPDATE "User" SET "phoneVerifiedAt" = now WHERE id = $userId AND "googleSub" = $sub AND "lockedAt" IS NULL AND "deletedAt" IS NULL RETURNING`. If no row is returned, return 403 "Account is locked", same as password sign-in, and do not create a session. Deleted accounts or accounts with Google unlinked receive the same response. `/otp` checks the same condition before sending (BR-28) |

The server sends codes through the `OtpSender` interface with one method `send(phone, code, channel)`. `channel` is `sms` in this brief, and `zalo` in brief F-018.

| `OTP_PROVIDER` | Where used | What it does |
|---|---|---|
| `esms` | Cloud Run | Calls the messaging provider API. See Open questions on choosing the provider |
| `dev` | Local machine only. API stops if `NODE_ENV` = `production` and `OTP_PROVIDER` = `dev` | Writes codes to the `DevOtpOutbox` table for tests and `verify-flow` to read. Does not log to console |
| unset | | No Google button, as in AC-19, because Google accounts cannot verify phone numbers |

The server stores `email` only when `email_verified` = `true`. `email` is for display only. A unique error on `googleSub` or `phone` becomes 409 or `google_error=taken`, never 500. The server reuses `isUniqueViolation` from `accounts.service.ts`, because Prisma 7 with driver adapter may return `23505` instead of `P2002`.

## Acceptance criteria

Tests mock Google with a discovery document and a JWT signing key created in the test. After the Reviewer approves, changing an AC changes the brief and requires a new review.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | No `User` with `sub` "g-111" | Google returns `sub` "g-111". User requests a code for `0901112233`, then submits name "Lan", that number, valid code, `consent` = `true` | 201. New `User` has `googleSub` = "g-111", `passwordHash` = null, `consentAt` and `phoneVerifiedAt` not null. `google_pending` cookie is deleted |
| AC-2 | Lan has `googleSub` "g-111" | Google returns `sub` "g-111" again | 302 to `/`, signed in to Lan's account |
| AC-3 | An has account `0901234567`, no `googleSub` | An unsigned-in person completes Google sign-up with number `0901234567` | 409. An's account is unchanged |
| AC-4 | An is signed in with password | An sends `link-start` with the right password, then Google returns `sub` "g-222" | An's `googleSub` = "g-222" |
| AC-5 | An is signed in | An sends `link-start` with a wrong password | 401. No redirect to Google |
| AC-6 | An starts linking, then signs in to Chi's account in another tab | Google calls callback with `mode` = `link` | 302 to `/?google_error=session`. Neither account gets the new `sub` |
| AC-7 | `sub` "g-222" belongs to An | Chi links Google with `sub` "g-222" | 302 to `/?google_error=taken` |
| AC-8 | Two `google_pending` cookies with the same `sub` "g-111". Two numbers `0901112233` and `0901112244`, each with its valid code | Two "Complete registration" requests sent at the same time | Exactly 1 request gets 201. The other gets 409. The losing request's code remains usable |
| AC-9 | Callback `state` differs from `state` in cookie | Google calls callback | 302 to `/?google_error=state`. No new session |
| AC-10 | `id_token` has `aud` different from `GOOGLE_CLIENT_ID`, or wrong `nonce`, or is expired | Server verifies `id_token` | 302 to `/?google_error=token`. No new session |
| AC-11 | Google returns `error=access_denied` | Google calls callback | 302 to `/?google_error=access_denied` |
| AC-12 | Lan has `googleSub` "g-111" and is locked | Google returns `sub` "g-111" | 302 to `/?google_error=locked` |
| AC-13 | `id_token` has `email_verified` = `false` | Lan completes registration | `User.email` = null |
| AC-14 | `google_pending` cookie is expired or tampered | User submits "Complete registration" | 400. No new account |
| AC-15 | Lan has Google only, no password | Lan signs in with phone number and any password | 401 "Wrong phone number or password" |
| AC-16 | Lan has Google only | Lan unlinks Google | 400 "Please set a password before unlinking Google" |
| AC-17 | An has a password and `googleSub` "g-222" | An unlinks Google | 200. An's `googleSub` = null |
| AC-18 | Chi's Google email matches An's saved email | Chi signs in with Google for the first time | Chi goes to R2. An's account is unchanged |
| AC-19 | `GOOGLE_CLIENT_ID` is not in the environment | User opens the sign-in screen | No "Continue with Google" button. Every `/api/auth/google/*` route returns 404 |
| AC-20 | One of the three `GOOGLE_*` variables is set, missing `GOOGLE_CLIENT_SECRET` or `GOOGLE_REDIRECT_URI` | API starts | API stops with a config error, like `assertSessionSecret` |
| AC-21 | A valid `google_pending` or `google_flow` value | Someone puts that value into the `session` cookie and calls `GET /api/auth/me` | 401 |
| AC-22 | An has `googleSub` "g-222" | An links Google with `sub` "g-333" | 302 to `/?google_error=taken`. An's `googleSub` stays "g-222" |
| AC-23 | Two link requests with the same `sub` "g-444" from two accounts sent at the same time | Server handles both | Exactly one account gets that `sub`. The other request gets `google_error=taken` |
| AC-24 | Two `google_pending` cookies with `sub` "g-111" and "g-555". Number `0901112233` has one valid code | Two "Complete registration" requests with that number and that code sent at the same time | Exactly 1 request gets 201. The other gets 400 "Code expired. Please request a new code" |
| AC-25 | Lan has `google_pending` cookie | Lan requests a code for `0901112233` | 200. `OtpSender.send` receives `0901112233`, a 6-digit code, and `sms`. `PhoneOtp` table has `codeHash`, no code |
| AC-26 | Lan has valid code `123456` | Lan submits "Complete registration" with `654321` | 400 "Wrong code". No new account. `attempts` = 1 |
| AC-27 | Lan has entered wrong code 4 times | Lan enters wrong code a 5th time, then enters the valid code | 5th time returns 400 and invalidates the code. Next attempt with valid code returns 400 "Code expired. Please request a new code" |
| AC-28 | Code was created at 10:00:00 | Lan submits the valid code at 10:05:01 | 400 "Code expired. Please request a new code" |
| AC-29 | Lan requests a code at 10:00:00 | Lan requests again at 10:00:30, then at 10:01:01 | 10:00:30 returns 429. 10:01:01 returns 200, and the old code can no longer be used |
| AC-30 | Number `0901112233` has received 5 codes this hour | Someone requests a 6th code for that number | 429. `OtpSender.send` is not called |
| AC-31 | Two "Complete registration" requests with same `sub` "g-111", same number, same valid code, sent at the same time | Server handles both | Exactly 1 request gets 201. The other gets 400 "Code expired. Please request a new code", or 409 "This number already has an account. Please sign in with your password, then link Google" when the first request has already committed. Only 1 account exists. |
| AC-32 | Number `0901234567` already belongs to An's account | Someone with `google_pending` cookie requests a code for that number | 409. `OtpSender.send` is not called |
| AC-33 | `OtpSender.send` throws an error | Lan requests a code | 503 "Cannot send code. Try again later". `PhoneOtp` has no new code for that number |
| AC-34 | `NODE_ENV` = `production` and `OTP_PROVIDER` = `dev` | API starts | API stops with a config error |
| AC-35 | Lan has no `google_pending` cookie | Lan requests a code | 400. `OtpSender.send` is not called |
| AC-36 | Number `0901112233` has valid code `123456` | 20 "Complete registration" requests with 20 different wrong codes sent at the same time, then one request with `123456` | `attempts` does not exceed 5. Request with `123456` gets 400 "Code expired. Please request a new code" |
| AC-37 | Lan has `google_pending` cookie | 2 requests for a code for `0901112233` sent at the same time | `OtpSender.send` is called exactly once. The other request gets 429 |
| AC-38 | IP `203.0.113.7` has sent 10 `/otp` requests this hour, with 10 cookies of different `sub` | 11th request from that IP | 429 with `retryAfter`. `OtpSender.send` is not called |
| AC-39 | Cookie with `sub` "g-111" has sent 5 `/otp` requests this hour, for 5 different numbers | 6th request with that cookie, from another IP | 429. `OtpSender.send` is not called |
| AC-40 | IP `203.0.113.8` has sent 9 `/otp` requests, each for a number that already has an account and received 409 | 10th and 11th requests from that IP | 10th request gets 409. 11th request gets 429: 409s are also counted |
| AC-41 | Lan has `google_pending` cookie | Lan requests a code with `consent` = `false` | 400. `OtpSender.send` is not called |
| AC-42 | An has a password, `phoneVerifiedAt` = null, linked `sub` "g-222" | Google returns `sub` "g-222". An requests a code (`google_verify`) then enters the valid code | Callback returns 302 to `/?google=verify` and no session. `OtpSender.send` receives `0901234567`. After valid code: 200, session created, `phoneVerifiedAt` not null. Next Google sign-in does not ask for a code |
| AC-43 | Server has sent 200 messages today | Lan requests a code | 503. `OtpSender.send` is not called. Log has `otp daily cap reached` and no phone number |
| AC-44 | Number `0901112233` has received 4 codes this hour, sent from Lan's other cookies and IPs. 5th code sent at 10:00 | Lan requests a code again at 10:02 (`otp-phone` rejects) | 429. The code sent at 10:00 remains usable until 10:05 |
| AC-45 | An has a valid `google_verify` cookie. Admin locks An after the cookie was created | An sends the valid code to `/verify` | 403 "Account is locked". No session. `phoneVerifiedAt` stays null. `/otp` with that cookie returns 403 and sends no message |
| AC-46 | `PhoneOtp` and `AuthThrottle` rows older than 1 day exist. This is the first send of the day | 2 `/otp` requests for 2 different numbers sent at the same time | Both return 200. No 500 or `40P01` error |
| AC-47 | `OtpSender.send` throws an error | Lan requests a code | 503. The `otp-phone` counter for that number and `otp-day` do not increase |

## Contract

| Endpoint | Change | Request | Response and errors |
|---|---|---|---|
| `GET /api/auth/providers` | new | — | 200 `{ google: boolean }` |
| `GET /api/auth/google/start` | new | — | 302 to Google · 404 when not configured |
| `POST /api/auth/google/link-start` | new | `password`, cookie `session` | 200 `{ url }` to Google · 401 |
| `GET /api/auth/google/callback` | new | `code`, `state` or `error` | 302 to `/` (R1, R5), `/?google=complete` (R2), `/?google=verify` (R1 when `phoneVerifiedAt` = null), or `/?google_error=<mã>` |
| `GET /api/auth/google/pending` | new | cookie `google_pending` | 200 `{ name, email }` · 404 |
| `POST /api/auth/google/otp` | new | `purpose` (`google_signup` or `google_verify`). For `google_signup`: `phone`, `consent`, cookie `google_pending`. For `google_verify`: cookie `google_verify`, server reads the account's number | 200 `{ resendAfter: 60 }` · 400 (missing cookie, invalid phone format, `consent` = false) · 403 (account locked, deleted, or Google unlinked, for `google_verify`) · 409 (number already has an account) · 429 `{ retryAfter }` · 503 |
| `POST /api/auth/google/complete` | new | `name`, `phone`, `code`, `consent`, cookie `google_pending` | 201 `{ id, name, role }` and cookie `session` · 400 (missing or invalid cookie, `consent` = false, wrong code, expired code) · 409 |
| `POST /api/auth/google/verify` | new | `code`, cookie `google_verify` | 200 `{ id, name, role }` and cookie `session` · 400 (missing or invalid cookie, wrong code, expired code) · 403 (account locked, deleted, or Google unlinked) |
| `POST /api/auth/google/unlink` | new | cookie `session` | 200 · 400 |

## Data

| Table | Change | Migration step |
|---|---|---|
| `User` | new: `googleSub` varchar(255), unique, nullable. `email` varchar(254), nullable | expand |
| `User` | `passwordHash` becomes nullable, for Google-only accounts. Password sign-in with `passwordHash` = null returns 401 like wrong password | expand |
| `User` | new: `phoneVerifiedAt` timestamptz, nullable. Existing accounts keep null | expand |
| `PhoneOtp` | new: `phoneKey` varchar(64) (= `keyedDigest(phone)` like `AuthThrottle`, does not store number), `purpose` varchar(30), `codeHash` char(64), `attempts` int, `sentAt`, `expiresAt` timestamptz. Primary key (`phoneKey`, `purpose`). Index on `expiresAt` for O10 | expand |
| `DevOtpOutbox` | new, only used when `OTP_PROVIDER` = `dev`: `phone` varchar(10), `code` char(6), `createdAt`. Empty table in production (AC-34) | expand |

Decision record: one new ADR, because adding an identity provider and allowing a null password are hard-to-reverse decisions. Intake, Data section, must add email and Google `sub` to account data.

## Environment and secrets

No file in the repo contains the values of these variables. `apps/api/.env.example` only has variable names, no values.

| Name | Type | Where | Value |
|---|---|---|---|
| `GOOGLE_CLIENT_ID` | env var | Cloud Run, `apps/api/.env` when running locally | Client ID of OAuth client "MONSPORT web" |
| `GOOGLE_CLIENT_SECRET` | secret | Secret Manager, secret `monsport-google-client-secret`. Cloud Run reads via `--update-secrets`. When running locally: `apps/api/.env` | Client secret of that client. Server calls `trim()` when reading |
| `GOOGLE_REDIRECT_URI` | env var | Cloud Run, `apps/api/.env` | `https://monsport-774323404592.asia-southeast1.run.app/api/auth/google/callback` on cloud. `http://localhost:5173/api/auth/google/callback` when running locally |
| `SESSION_SECRET` | secret, existing | Secret Manager `monsport-session-secret` | Also signs `google_flow` and `google_pending` cookies, and hashes OTP codes (O2) |
| `OTP_PROVIDER` | env var | Cloud Run, `apps/api/.env` | `esms` on cloud, `dev` when running locally |
| `OTP_DAILY_CAP` | env var | Cloud Run | Maximum messages per day (O5b). Default 200 |
| `ESMS_API_KEY`, `ESMS_SECRET_KEY` | secret | Secret Manager `monsport-esms-api-key`, `monsport-esms-secret-key` | From the messaging provider account |
| `ESMS_BRANDNAME` | env var | Cloud Run | Brandname registered with carriers |

## Your tasks with the messaging provider

Agents cannot create accounts. You do these steps. The variable names above assume you choose eSMS. With another provider, an agent changes the adapter and variable names.

1. Choose a provider (Open questions). Create an account and top up balance.
2. Register an SMS brandname, for example "MONSPORT", for OTP messages. This step requires paperwork and may take several days.
3. Create the two secrets in Secret Manager as in step 8 below, and grant permissions as in step 9.
4. Tell the agent the brandname. The brandname is not a secret.

## Your tasks in the Google Cloud console

Work in the Google Cloud project running MONSPORT. Steps 1 to 7 are in the Google Auth Platform page.

1. Open "Google Auth Platform", select "Branding". Fill in app name "MONSPORT" and your support email. Add the home page link and privacy policy link.
2. In "Branding", add the app domain to "Authorized domains". See the risk about `run.app` below.
3. Open "Audience". Select "External". Keep status "Testing", and add your Gmail address to test users.
4. Open "Data access". Add scopes `openid`, `.../auth/userinfo.email`, and `.../auth/userinfo.profile`. Add no other scope.
5. Open "Clients", click "Create client", select "Web application", name it "MONSPORT web".
6. Add the two "Authorized redirect URIs": the cloud URL and the local URL from the table above. Leave "Authorized JavaScript origins" empty.
7. Click "Create". Copy the client secret immediately, because the console only shows it once.
8. Open "Secret Manager" in the console, click "Create secret". Name it `monsport-google-client-secret`, paste the client secret into "Secret value", then click "Create secret". This avoids the newline character that PowerShell adds when piping.
9. Grant the Cloud Run service account the `roles/secretmanager.secretAccessor` role on that secret, as `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md` does for `monsport-session-secret`.
10. Send the client ID to the agent. The client ID is not a secret. The agent runs `gcloud run services update` to add `GOOGLE_CLIENT_ID`, `GOOGLE_REDIRECT_URI`, and the secret.
11. When everything works, return to "Audience" and click "Publish app".

## Build order (when the brief is accepted)

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | ADR, intake and requirements docs, contract and schema | `docs/en/adr/`, `docs/en/requirements/` (data dictionary, business rules for R1 to R8 and O3 to O9, intake: Zalo row pointing to brief F-018), `packages/shared/src/` (including personal data protection notice), `apps/api/prisma/` | Migration on real Postgres |
| 2 | Server: OTP service (O1 to O8, `OtpSender`, `dev` and `esms` adapters), OIDC flow, rules R1 to R7, separate signing key per cookie (including `session.ts`), startup config check | `apps/api/src/modules/otp/`, `apps/api/src/modules/auth/` (including `throttle.service.ts`), `apps/api/src/app.module.ts`, `apps/api/src/main.ts`, `apps/api/.env.example`, `apps/api/package.json`, `pnpm-lock.yaml`, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md` | AC-1 to AC-47, with mocked Google and `OtpSender`. This PR runs `rule-review` |
| 3 | Screens: Google button, "Complete registration" form with phone number field, "Send code" button, code field and 60-second countdown, "Verify phone number" screen for `/?google=verify` (send code to account's number, code field), link and unlink, error messages for each `google_error` | `apps/web/src/features/auth/`, `apps/web/src/app/`, `.agents/skills/verify-flow/` | AC-1, AC-19, AC-26, AC-42 on screen |
| 4 | Enable on live, after "Your tasks" items | Cloud Run (vars and secrets), `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`, `PROGRESS.md` | You sign up with Google on a real phone and receive SMS |

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Account takeover via duplicate email or phone number | Linking rules | Only `sub` identifies. No auto-linking (R4, R7). Review in a fresh session |
| Stolen session used to attach someone else's Google | R5 | Linking requires re-entering password. Callback checks `userId` in cookie. AC-5, AC-6. `link-start` uses the same wrong-login limit as `POST /api/auth/login` (`PROGRESS.md`, Next step 1) |
| Forge `session` cookie using a Google cookie | Cookie signing | Each cookie has its own key, payload has `typ`. AC-21. Review in a fresh session |
| CSRF and replay on callback | `state`, `nonce`, PKCE | `google_flow` cookie is signed, lives 10 minutes, deleted after one use. AC-9, AC-10 |
| Concurrency: two completions or two links | R3, R5 | Unique index decides. `P2002` becomes 409. AC-8 |
| `client_secret` leak | Secret Manager | Only Cloud Run reads the secret. No logging, no commit |
| `run.app` is not your domain | Branding, Authorized domains | Google may refuse to publish without domain verification. If so, a custom domain pointing to Cloud Run is needed |
| Schema: nullable `passwordHash` | PR 1 | Password sign-in checks null before argon2. AC-15. Review in a fresh session |
| Personal data: storing email and `sub` | `User.email`, `User.googleSub` | Only store email when `email_verified`. Delete both on account deletion (R8). Personal data protection notice adds email, Google, and sending phone numbers to the messaging provider |
| OTP code guessing | O4, O5 | 5 wrong attempts per code, 5 codes per number per hour: at most 25 guesses out of 10^6 codes per hour. Wrong attempts counted with one conditional SQL statement, so concurrent requests cannot bypass the limit. AC-27, AC-30, AC-36 |
| Probing whether a number has an account, via 409 on `/otp` | O5 | `otp-ip` and `otp-sub` also count 409s (AC-40). Probing rate equals `/register` (20 per IP per hour) |
| Locking another person's number by repeatedly requesting codes | O5 | One Google account can send 5 codes to an unregistered number within 5 minutes. That number exhausts `otp-phone`, and the owner cannot sign up until the hour ends. Accepted for v1: an attacker needs one Google account per hour blocked, and spends 5 messages. Review after the trial week, with decision 8 of `PROGRESS.md` |
| SMS cost from code-sending spam | O3, O5, O5b, R4 | Only a user with a valid `google_pending` cookie can request a code (AC-35). Rate limits by IP, `sub`, and number. Daily cap (AC-43). Numbers with an existing account receive no message (AC-32) |
| Sending phone number to a third party before user consent | O9 | `/otp` requires `consent` = `true` (AC-41) |
| Code leak via logs | O2, `dev` adapter | Only stores the hash. `dev` adapter writes to a table, not to console, and does not run in production (AC-34) |

## Assumptions

- Each account has at most one Google account. One Google account belongs to at most one MONSPORT account.
- Accounts created with Google always have role `USER`.
- Accounts created before F-004 keep `phoneVerifiedAt` = null, and continue to work as before. You only requested verification for Google accounts.
- Google accounts already verified their number at sign-up. Subsequent sign-ins (R1) do not ask for OTP again.
- Linking Google to a password account (R5) only asks for the password. The first Google sign-in of that account asks for OTP (R1), because you requested that signing in with Gmail must verify the number.
- The minutes, wrong-attempt count, send limits, and daily cap in O1 to O5b are values chosen by the agent. You can change them.
- Google-only accounts cannot unlink until a set-password flow exists.
- Library: `openid-client` (new dependency), because it handles discovery, PKCE, and `id_token` verification. The Coder reads the docs via Context7 before coding.
- The `google_flow` cookie uses `SameSite=Lax`, because Google calls back with a cross-site GET redirect.
- AC-31 accepts 409 as well: the server checks the phone number before checking the code (R4, AC-40), so when the first request has already committed, the second request gets 409. The test flaked on 12/11/2026 because it only accepted 400.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Choose messaging provider: eSMS (SMS and Zalo ZNS on one account), another Vietnamese provider, or Google Firebase Phone Auth. What is the price per message (intake Open item 5) | You | Yes, blocks PR 4. Does not block PR 1 to 3 |
| Use a custom domain for MONSPORT? | You | Yes, blocks the "Publish app" step if Google requires domain verification |
| Do Google-only users need to set a password? | You | No |

## Sources

- Google, OpenID Connect: https://developers.google.com/identity/openid-connect/openid-connect
- Google Cloud, manage OAuth clients: https://support.google.com/cloud/answer/15549257
- Google Cloud, Audience and test users: https://support.google.com/cloud/answer/15549945
- Zalo, Social API (`graph.zalo.me/v2.0/me` has no phone number): https://docs.zaloplatforms.com/docs/Social
- eSMS, multi-channel Zalo then SMS sending: https://developers.esms.vn/esms-api/ham-gui-tin-nhan-zns/ham-gui-tin-nhan-multichanel
- Google Identity Platform, SMS pricing by country: https://cloud.google.com/identity-platform/pricing

## Done when

- The Reviewer approves the brief. You answer the questions blocking PR 4.
- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
