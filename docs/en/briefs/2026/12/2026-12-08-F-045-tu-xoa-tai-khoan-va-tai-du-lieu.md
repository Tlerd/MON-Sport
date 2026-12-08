---
style: ste80
lang: en
---

# F-045: Users delete their own account and download their data

Status: ready to build
Source: `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, criteria C8, C17, and V2, and the section "What Agents Can Do in Code", row 3. Deletion rules: intake V1, section "Data", BR-26, and BR-38.

## Goal

A player (role `USER`) can download a copy of their personal data and delete their own account on the web, without a request to the operator. Deletion takes effect at once. It replaces the name and phone number with "Người dùng đã xóa", removes the Google link, the email, the devices, the notifications, the tokens, and the sessions. Bookings, matches, and ratings stay for statistics and for the retention duties of the law. The privacy policy, the operating regulations, and `PRIVACY_NOTICE` describe the new functions and stop saying that the app has no deletion.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Delete and download on the app (`apps/mobile`) | Build web first (`docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`) | Step 3 of this brief |
| Self-service deletion for venue owners and staff | A venue owner holds venues, courts, staff, and bookings of other people. A venue owner signs a contract with the platform (Decree 248/2026 Art. 18). Staff belong to a venue owner, who already locks them (brief F-031) | "Decisions", row 1 |
| Download for venue owners and staff | Their data is mostly business data of the venue. One player flow first | "Decisions", row 1 |
| Self-service edit of name and phone number (Law 91/2025 Art. 13) | Phone number is the login and the OTP target. A change needs OTP (brief F-048) | Brief after F-048 |
| Separate "withdraw consent" and "restrict processing" buttons (Law 91/2025 Art. 10) | Without consent the app cannot run the account, so withdrawing consent equals deletion here. Restriction needs a new account state | Later brief. Until then, the contact point handles it |
| Deleting customer data that a venue owner typed for a phone booking (`Booking.customerName`, `customerPhone`) | The customer has no account, so the app cannot prove who asks | Brief F-046 (complaint channel) |
| Delay or "undo" period before deletion | Decree 356/2025 Art. 5 Cl. 4 allows 20 days, but an undo period adds a scheduled job and a new account state. The confirm step below prevents mistakes | When users ask for it |
| Purging Cloud SQL backups | Backups roll off after 7 days (`docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). The privacy policy states this | Never in code |
| Login and content logs | No such logs exist yet (brief F-047) | F-047 states how deletion treats its logs |
| MCP tool for deletion or download | Deletion must have a human confirm step on the screen | Never |

## Research

The agent read these texts on 08/12/2026. Recheck after 08/03/2027. URLs are in `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, sources [3], [4], [5], and [9].

| Requirement | Legal basis |
|---|---|
| The data subject has the right to request provision, deletion, and restriction of their data, and to withdraw consent | Law 91/2025 Art. 4 Cl. 1 b, d |
| The operator must make the exercise of rights easy, and must not obstruct it | Law 91/2025 Art. 4 Cl. 4 |
| The data subject must not obstruct the legal duties of the controller, or harm the rights of other people, when they use their rights | Law 91/2025 Art. 4 Cl. 3 b, c |
| Deletion happens on the data subject's request, when they accept the risks and damage that can follow | Law 91/2025 Art. 14 Cl. 1 a |
| The controller refuses deletion in the cases of Art. 19 (for example, a duty under another law). When it cannot delete for a valid reason, it tells the data subject | Law 91/2025 Art. 14 Cl. 2, Cl. 5 |
| Deletion uses safe measures and prevents unauthorized recovery | Law 91/2025 Art. 14 Cl. 3, Cl. 4 |
| The controller gives the data subject their data on request, unless it harms the life, health, or property of other people | Law 91/2025 Art. 15 Cl. 2 a |
| Withdrawing consent does not undo processing done before the withdrawal | Law 91/2025 Art. 10 Cl. 4 |
| The controller publishes clear procedures and forms for each right | Decree 356/2025 Art. 5 Cl. 1 |
| Provide data: respond in 2 working days, complete in 10 days | Decree 356/2025 Art. 5 Cl. 3 |
| Delete data: respond in 2 working days, complete in 20 days, or 30 days through a processor or a third party | Decree 356/2025 Art. 5 Cl. 4 |
| The controller keeps the consent evidence, and carries the burden of proof in a dispute | Decree 356/2025 Art. 6 Cl. 2 |
| The platform lets sellers download contract data for 3 years | Decree 248/2026 Art. 18 (audit, criterion V1) |
| System logs of account, login, logout, and IP are kept for at least 12 months | Decree 333/2026 Art. 16 (audit, criterion V10; summary only) |

Result for this brief:

- Self-service deletion and download complete at once, so they meet the 10-day and 20-day limits.
- The kept rows (bookings, matches, ratings) no longer hold a name, phone number, or email. They hold only the account `id`, which no longer links to a person. Bookings stay because venue owners keep their contract data (Decree 248/2026 Art. 18).
- Deletion waits while the user has a future booking or a future match. A booking is a deal with a venue owner, so cancelling it for them would harm the venue owner and the other players (Law 91/2025 Art. 4 Cl. 3 c). The user cancels or leaves with the existing functions, then deletes.

## Terms

| Term | Meaning |
|---|---|
| Deleted account | A `User` row with `deletedAt` not null. Its name is "Người dùng đã xóa". Its phone column holds its own `id` (see "Data") |
| Open commitment | A booking with source `APP` that the user created, `endAt` after now, and status `CONFIRMED`, or status `PENDING` with `confirmDeadline` null or not passed (BR-8). Or a `MatchPlayer` row of the user in a match with status `OPEN` or `FULL` whose booking is an open commitment by the same test: status `ACTIVE` while the booking `endAt` is after now, or status `PENDING` while the booking `startAt` is after now (BR-52). A hosted match is covered by its booking. A cancelled match or an expired request never blocks deletion |
| Data copy | The JSON file `AccountExport` that the download returns |

## Acceptance criteria

### API: download (step 1)

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Logged-in `USER` | `GET /api/account/export` | 200, `Content-Type: application/json`, `Content-Disposition: attachment; filename="monsport-du-lieu-<YYYY-MM-DD>.json"`. Body parses with `AccountExport` |
| AC-2 | `USER` with bookings, hosted matches, joined matches, ratings received, ratings given, notifications, push devices, access tokens, and OAuth connections | `GET /api/account/export` | Each section of `AccountExport` holds exactly the rows of this user. Rows of other users are absent |
| AC-3 | Same as AC-2 | `GET /api/account/export` | The body has no `passwordHash`, no token hash, no `p256dh`, no `auth` key, no full push endpoint (origin only), and no rater id in `ratingsReceived`. It has no booking with source `PHONE` |
| AC-4 | Not logged in | `GET /api/account/export` | 401 |
| AC-5 | `OWNER`, `STAFF`, or `ADMIN` | `GET /api/account/export` | 403 |
| AC-6 | `USER` already made 5 downloads in the last hour | Sixth `GET /api/account/export` | 429 with `Messages.tooManyAttempts` and `Retry-After` (counter `account-export`, BR-61) |

### API: delete (step 1)

| Label | Given | When | Then |
|---|---|---|---|
| AC-7 | `USER` with a password, no open commitment | `POST /api/account/delete` with `{ confirm: "XÓA TÀI KHOẢN", password: <correct> }` | 204. The session cookie is cleared. In the DB: `deletedAt` = now, `name` = "Người dùng đã xóa", `phone` = the user `id`, `passwordHash`, `googleSub`, `email`, `phoneVerifiedAt`, `skillLevel` = null, `sessionsValidFrom` = now |
| AC-8 | Same as AC-7 | Same call | In the same transaction: `PhoneOtp` rows for the old phone key, the user's `Notification` and `PushSubscription` rows are deleted. `AccessToken` and `OAuthConnection` rows of the user get `revokedAt` = now when null (BR-62). `OAuthRequest` rows are not touched in this transaction: they expire in 10 minutes (the code in 1 minute) and are purged 1 day after expiry, and the code exchange already refuses a deleted user |
| AC-9 | Same as AC-7 | Same call | `Booking`, `Match`, `MatchPlayer`, and `PlayerRating` rows of the user are unchanged. `id`, `role`, `lockedAt`, `staffVenueId`, `consentAt`, `consentVersion`, and `createdAt` are unchanged |
| AC-10 | `USER` signed up with Google, no password | `POST /api/account/delete` with `{ confirm: "XÓA TÀI KHOẢN" }` | Same as AC-7 and AC-8. No password is asked |
| AC-11 | `USER` with a password | Body has a wrong or missing `password` | 403 "Mật khẩu không đúng". DB unchanged. The call counts toward counter `account-delete` (BR-61) |
| AC-12 | Any `USER` | `confirm` is not exactly "XÓA TÀI KHOẢN" | 400 `Messages.invalid`. DB unchanged |
| AC-13 | `USER` with an open commitment | Valid delete call | 409 with message "Bạn còn lịch đặt sân hoặc trận chưa diễn ra. Hãy hủy hoặc rời trước khi xóa tài khoản" and `blockers`: a list of `{ kind: "BOOKING" \| "MATCH", id, startAt }`. DB unchanged |
| AC-14 | `USER` whose open commitments all ended (`endAt` before now) | Valid delete call | 204 as in AC-7 |
| AC-15 | `OWNER`, `STAFF`, or `ADMIN` | `POST /api/account/delete` | 403. DB unchanged |
| AC-16 | Not logged in | `POST /api/account/delete` | 401 |
| AC-17 | 5 failed delete calls for the user in 15 minutes | Sixth call | 429 with `Messages.tooManyAttempts` and `Retry-After` (BR-61) |
| AC-18 | Deleted account | Login with the old phone and password, Google login with the old Google account, an old session cookie, an old access token, an old OAuth token | Each fails the same way as for an unknown account. The old phone number and Google account can register a new account |
| AC-19 | Deleted account was a player in a past match or the creator of a past booking | Host opens the match. Venue owner or staff opens the booking list, schedule, or finance page | The name shows "Người dùng đã xóa". The phone is `null`, also in `MatchDetailView` for the host. No view returns the stored phone value of a deleted account. The finance page still counts the deleted account's bookings in `totalCustomers` and `returningCustomers` |
| AC-20 | User sends a booking request, opens a match, or joins a match in parallel with deletion | Both calls run | Either deletion returns 409 (the new row is an open commitment), or the other call returns 401. No open commitment exists for a deleted account (BR-63) |

### Web (step 2)

| Label | Given | When | Then |
|---|---|---|---|
| AC-21 | `USER` on `/ho-so` | Page loads | A section "Dữ liệu của bạn" has a "Tải dữ liệu" button and a "Xóa tài khoản" button |
| AC-22 | AC-21 | Click "Tải dữ liệu" | The browser saves the file from AC-1. API errors show with `errorMessage` |
| AC-23 | AC-21 | Click "Xóa tài khoản" | A dialog states what is deleted, what stays, that deletion cannot be undone, and links to "Chính sách bảo mật". It suggests "Tải dữ liệu" first. It has a text field for "XÓA TÀI KHOẢN", a password field only when the account has a password, a disabled "Xóa vĩnh viễn" button, and "Hủy" |
| AC-24 | Dialog from AC-23 | The typed text is not exactly "XÓA TÀI KHOẢN" | "Xóa vĩnh viễn" stays disabled. No API call |
| AC-25 | Dialog from AC-23 | Valid input, API returns 204 | The web clears the session state and opens `/` with the message "Tài khoản của bạn đã được xóa" |
| AC-26 | Dialog from AC-23 | API returns 409 | The dialog lists each blocker with its date and a link to `/lich-cua-toi`. It does not close |
| AC-27 | Dialog from AC-23 | At 390px width | No horizontal scroll. Buttons are at least 44px tall. Focus stays in the dialog, and Esc closes it |
| AC-28 | `SessionUser` from `/api/auth/me` | Page `/ho-so` | The password field shows only when `SessionUser.hasPassword` is true |

### Legal text (step 2)

| Label | Given | When | Then |
|---|---|---|---|
| AC-29 | `PRIVACY_NOTICE`, sections `thoi-gian-luu`, `xem-sua`, `xoa-han-che` of "Chính sách bảo mật", and section on account deletion of "Quy chế hoạt động" | Test reads the text | No sentence says the app has no self-service deletion or no data download. The text names the page `/ho-so`, the section "Dữ liệu của bạn", what deletion keeps, and the 7-day backup period. Owners and staff still use the contact point |
| AC-30 | The legal text changed | Test reads `LEGAL_DOCS_VERSION` and `LEGAL_DOCS_EFFECTIVE` | Both equal the date of step 2. Users see the consent screen of F-044 again |

## Contract

`packages/shared/src/account-data.ts` (new):

- `DELETE_CONFIRM_TEXT = 'XÓA TÀI KHOẢN'`.
- `DeleteAccountRequest = z.object({ confirm: z.literal(DELETE_CONFIRM_TEXT), password: z.string().min(1).max(128).optional() }).strict()`.
- `DeleteAccountBlocker = z.object({ kind: z.enum(['BOOKING', 'MATCH']), id: z.uuid(), startAt: Instant })`.
- `AccountExport = z.object({ exportedAt, legalDocsVersion, account, bookings, matchesHosted, matchesJoined, ratingsReceived, ratingsGiven, notifications, pushDevices, accessTokens, oauthConnections })`.
  - `account`: `id`, `name`, `phone`, `role`, `email` (nullable), `googleLinked` (boolean), `phoneVerifiedAt`, `skillLevel`, `consentAt`, `consentVersion`, `createdAt`.
  - `bookings` (source `APP`, `createdById` = user): `id`, `venueName`, `courtName`, `sport`, `startAt`, `endAt`, `status`, `priceTotal`, `paidAtVenue`, `seriesId`, `createdAt`, `confirmedAt`, `cancelledAt`.
  - `matchesHosted`: `id`, `bookingId`, `sport`, `capacity`, `pricePerSlot`, `status`, `joinMode`, `createdAt`.
  - `matchesJoined`: `matchId`, `status`, `joinedAt`, `leftAt`.
  - `ratingsReceived`: `matchId`, `stars`, `noShow`, `createdAt`. No rater.
  - `ratingsGiven`: `matchId`, `playerName`, `stars`, `noShow`, `createdAt`.
  - `notifications`: `type`, `bookingId`, `matchId`, `readAt`, `createdAt`.
  - `pushDevices`: `endpointOrigin`, `createdAt`.
  - `accessTokens`: `name`, `prefix`, `scope`, `expiresAt`, `lastUsedAt`, `revokedAt`, `createdAt`.
  - `oauthConnections`: `clientName`, `scope`, `lastUsedAt`, `revokedAt`, `createdAt`.
- `SessionUser` adds `hasPassword: z.boolean()`.
- `DELETED_USER_NAME = 'Người dùng đã xóa'`.

API (new module `apps/api/src/modules/account/`):

- `GET /api/account/export`, session, role `USER`. Returns `AccountExport` as an attachment.
- `POST /api/account/delete`, session, role `USER`, body `DeleteAccountRequest`. Returns 204, 400, 403, 409 `{ message, blockers: DeleteAccountBlocker[] }`, or 429.

The NestJS API (`apps/api`) holds this feature. Rust migration step 6 (pull request #365) ports the core auth routes, including `/api/auth/me`, to `apps/api-rs` with contract parity. If that step is on `main` when step 1 starts, step 1 also adds `hasPassword` to the Rust `me` response and keeps the `deletedAt` checks of AC-18 in the Rust auth routes, so the parity tests stay green. The account routes stay in NestJS.

## Data

- `User.phone` changes from `VarChar(10)` to `VarChar(36)`, so a deleted account can hold its own `id`. The value stays unique and fails the `Phone` regex, so no login or search matches it. The migration only widens the column. No backfill.
- No new table. No new column.
- Update `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `User.phone` (length, value for a deleted account), `User.deletedAt` (BR-26, BR-62).
- Add to `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-61: A user may download their data at most 5 times an hour (counter `account-export`). The delete call allows at most 5 failed attempts in 15 minutes for each user (counter `account-delete`).
  - BR-62: Deletion (BR-26, BR-38) also nulls `passwordHash` and `skillLevel`, sets `phone` to the account `id`, deletes the user's `Notification` and `PushSubscription` rows, revokes the user's access tokens and OAuth connections, and ends all sessions. `consentAt` and `consentVersion` stay as consent evidence (Decree 356/2025 Art. 6 Cl. 2). `OAuthRequest` rows expire in 10 minutes and are purged 1 day later. Deletion does not change them. Every other `User` field stays (AC-9).
  - BR-63: A user with an open commitment cannot delete their account. The delete transaction locks the `User` row `FOR UPDATE` before it checks. The booking request, match open, and match join transactions lock the same `User` row `FOR SHARE` and check `deletedAt`. Lock order: `Venue` (`FOR SHARE`, where the flow locks it), then `User`, then `Court`, then `Booking` or `Match`. The delete transaction locks only the `User` row, then deletes `PhoneOtp`, `Notification`, and `PushSubscription` rows. It never locks `Venue`, `Court`, `Booking`, or `Match`, and never calls `expireBookings`. It runs through `retryOnDeadlock`. `GoogleAuthService.verify` and `GoogleAuthService.callbackLink` lock or update the `User` row before they touch `PhoneOtp`, and write only where `deletedAt` is null. `SubscriptionsService.save` checks `deletedAt` after its `User` lock.
- Amend BR-26: the name is replaced with "Người dùng đã xóa"; the phone number is replaced with the account `id` and never shown.

## Steps

| Step | Branch | Paths | Criteria |
|---|---|---|---|
| 1 | `feat/f045-1-account-api` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<new>_f045_phone_length/`, `apps/api/src/generated/prisma/**`, `apps/api/src/modules/account/` (new), `apps/api/src/app.module.ts`, `apps/api/src/modules/auth/` (throttle counters, `hasPassword`, `SessionUser`, and `GoogleAuthService` for BR-63), `apps/api/src/modules/bookings/` and `apps/api/src/modules/matches/` (only the `FOR SHARE` check of BR-63 and the `null` phone of AC-19), `apps/api/src/modules/finance/` (only AC-19: group customers by `createdById` for `APP` bookings), `apps/api/src/modules/push/` (only the `deletedAt` check of BR-63), `apps/api/src/modules/idor.e2e.test.ts`, `apps/api-rs/src/modules/auth/` and `harness/contract-parity/` (only when Rust step 6 is merged: `hasPassword` and AC-18), `packages/shared/src/account-data.ts`, `packages/shared/src/booking.ts` (`SessionUser`), `packages/shared/src/match.ts` and `packages/shared/src/match.test.ts` (the `MatchDetailView` refine allows a `null` phone for a deleted player when the viewer is the host), `packages/shared/src/index.ts`, tests next to them, tests and fixtures building `SessionUser` in `apps/web/src/` and `apps/mobile/src/` (only add field), `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `PROGRESS.md`, `@map.md` | AC-1 to AC-20 |
| 2 | `feat/f045-2-web-account-data` | `apps/web/src/features/account/` (new), `apps/web/src/app/pages.tsx` (only `ProfilePage`: render the account data section, pass `hasPassword`, clear the session, and open `/`), `packages/client/src/` (the 409 `blockers` on `ApiError`, and a file download that reads `Content-Disposition`; tests next to them), `apps/web/src/app/styles.css`, `packages/shared/src/legal/`, `packages/shared/src/account.ts` (`PRIVACY_NOTICE`), `packages/shared/src/legal.test.ts`, `packages/shared/src/account.test.ts`, tests next to them, `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` (C8, C17), `PROGRESS.md`, `@map.md` | AC-21 to AC-30 |
| 3 | `feat/f045-3-mobile-account-data`. Starts when step 2 runs stable on live | `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/account/` (new), `packages/shared/src/legal/`, `packages/shared/src/legal.test.ts`, `packages/shared/src/account.ts`, and `packages/shared/src/account.test.ts` (only the text that says where the function runs; a text change bumps `LEGAL_DOCS_VERSION` and `LEGAL_DOCS_EFFECTIVE` as in AC-30), tests next to them, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-21 to AC-27 on the app (tab "Tôi") |

Each step is one pull request that passes `pnpm check` on its own. The legal text changes in step 2, with the web screen, so no text promises a function that is not live.

## Edit boundaries

- May edit: the paths in "Steps", in their own step.
- Leave unchanged without approval: `apps/api-rs/` (except the step 1 paths above), `apps/web/src/features/auth/` (except tests that build `SessionUser`), the booking form, `DESIGN.md`, `REVIEW.md`.

## Review

Step 1 changes the schema, personal data, and concurrency: strongest model, Neon Reviewer, a Carbon pass, `security-auditor`, and the skill `rule-review` (`AGENTS.md`, "Autonomy"). Step 2 changes legal text and a screen: Neon Reviewer, `rule-review`, and `verify-flow` locally.

| Risk | Where | Control |
|---|---|---|
| Deletion leaves personal data in a row | Step 1 | AC-7, AC-8. A test lists every `User` field and every table with a `userId`, and fails when a new one has no rule in BR-62 |
| Download leaks data of other people | Step 1 | AC-2, AC-3. IDOR test in `apps/api/src/modules/idor.e2e.test.ts` |
| A booking is created for an account that is being deleted | Step 1 | AC-20, BR-63, lock order |
| A deleted account can log in again | Step 1 | AC-18 |
| A view breaks on the widened `phone` value | Step 1 | AC-19. Views return `null` for a deleted account |
| Legal text promises more than the app does | Step 2 | AC-29 |

## Assumptions

| Assumption | Why |
|---|---|
| Deletion is immediate, with a typed confirm text and the password | Meets the 20-day limit at once. The confirm step replaces an undo period. The password proves the person at the screen owns the account |
| Google-only accounts confirm with the text only | They have no password. The session is already a Google login. Asking Google again adds a redirect flow |
| The deleted phone column holds the account `id`, not "Người dùng đã xóa" | The column is unique, so one text value cannot hold many deleted accounts. Making it nullable changes every type that reads `User.phone`. The screen still shows "Người dùng đã xóa" |
| Ratings received and given stay | Intake V1 keeps matches for statistics. After deletion the rows link to no person |
| `consentAt` and `consentVersion` stay | Decree 356/2025 Art. 6 Cl. 2 puts the burden of proof on the controller. The values hold no personal data |
| The user cancels or leaves open commitments first | Cancelling for them can harm the venue owner and other players (Law 91/2025 Art. 4 Cl. 3 c). A booking inside the 6-hour limit (UC-6) blocks deletion until it ends; this is at most one day |
| Download is a JSON file | A machine-readable format that the user can also open. Decree 356/2025 does not set a format |
| Changing the legal text bumps `LEGAL_DOCS_VERSION` | F-044 assumption: any document change makes every user consent again |

## Decisions

The agent decided both questions by the "Autonomy" section of `AGENTS.md`: it chose the safer option. Neither blocks a step. The owner can change either one later in a new brief.

| Question | Decision | Why |
|---|---|---|
| Venue owners and staff: self-service delete and download, or only through the contact point? | Contact point. The platform owner handles a request by hand within 20 days (Decree 356/2025 Art. 5 Cl. 4). `HUMAN_DECISIONS.md` row 6 already holds this default, so no new row | A venue owner holds venues, courts, staff, and bookings of other people, and has a contract with the platform (Decree 248/2026 Art. 18). Self-service deletion could break the bookings of players |
| Should deletion cancel the user's future bookings and leave their matches, instead of blocking? | Block with 409 (AC-13) | Blocking changes no other person's data. Cancelling for the user can harm the venue owner and other players (Law 91/2025 Art. 4 Cl. 3 c). The user can cancel or leave with the existing functions |

## Done when

- Every AC has a passing test with its label in the name.
- `pnpm check` passes on the last pull request of each step.
- The reviews in "Review" are complete.
- The audit `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` shows C8 as "Partial" (owners and staff remain) and C17 as "Pass".
