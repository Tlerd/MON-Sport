---
style: ste80
lang: en
---

# F-011: Open match, view lobby, and cancel match

Status: accepted (approved by you and passed by Reviewer round 2 on 18/10/2026)
Source:

- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`:
  - UC-7: "Open a match in the lobby on one of your bookings".
  - UC-8 (steps 1–2): "View lobby, filter by sport and date".
  - UC-9: "Cancel match".
  - Section "UC-7, UC-8: lobby" (steps 1–3), section "Match status", section "Permissions", Acceptance UC-7 and UC-9, Assumptions.
- `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-4 (4.1), UC-6 (step 4), UC-7 (7.0, 7.0.E1), UC-8 (8.0 steps 1–2), UC-9 (9.0, 9.0.E1).
- `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-8, BR-11, BR-12, BR-13, BR-14, BR-16, BR-17, BR-19, BR-20, BR-22, BR-25, BR-27.
- `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `Match`, `MatchPlayer`, `MatchStatus`, `MatchPlayerStatus`.
- `docs/en/requirements/2026/10/2026-10-16-models.md`: Figure 5, Figure 6, Figure 8.
- Brief `F-009-nguoi-dung-huy-booking-va-xem-lich-su.md`: non-goal "Cancel the match linked to the booking (UC-6 step 4)".

## Goal

A host can open a match on one of their "Pending" or "Confirmed" bookings and can cancel that match, while users can view and filter open matches in the lobby. Verify with the intake example: open a 4-slot badminton match, priced at 50,000 VND per slot on a 20:00–21:00 pending booking, the lobby shows the match with the "Unconfirmed" label, and when the host cancels the match, both the match and the booking transition to "Cancelled".

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Match joiners click to join a match, leave a match, view match details, and view the list of joined matches (UC-8 steps 3–5, 8.1, 8.2, BR-15, BR-18) | Split out so each brief has at most 3 pull requests. The `MatchPlayer` schema is still created in this slice so the table does not need a second migration | Brief F-012 |
| Lobby updates automatically within 2 seconds via SSE (UC-7, UC-8) | Needs to be combined with match join and leave events | Brief F-012 |
| Send Web Push notifications and in-app notifications when a match is cancelled (UC-9 step 3, UC-14) | UC-14 comes after UC-7..UC-9 in the intake launch order | Brief for UC-14 |
| Edit slot count or price per slot after opening a match | The intake has no edit-match action. The host cancels the match and books again if needed | When requested |
| Open a new match on the same booking after the old match is cancelled | Every flow that cancels a match (BR-16, BR-17, UC-6 step 4) also cancels, rejects, or expires the booking. `Match.bookingId` is unique (BR-13) | Not planned |
| Collect slot fees in the app | In the first version, the host collects fees at the court (intake, Out of scope) | Future version |

## Acceptance criteria

Shared data: each test recreates this data before running, like `apps/api/src/modules/bookings/cancel-bookings.e2e.test.ts`.

- Admin (`0900000000`).
- Owner "Bình" (`0912345678`) manages "Cầu lông A" (address "10 Nguyễn Huệ", phone `0911111111`, opens 06:00, closes 23:00) with "Sân 1" (`BADMINTON`) and "Sân 2" (`FOOTBALL`).
- Owner "Dũng" (`0912345679`) manages "Cầu lông B" with "Sân 1" (`BADMINTON`).
- Users "An" (`0901234567`) and "Chi" (`0901234568`).
- Current time is 20/11/2026 10:00 `Asia/Ho_Chi_Minh`, unless a row states another time. All times below are on 20/11/2026.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | An has a "Pending" booking 20:00–21:00 on "Sân 1" (`BADMINTON`) at "Cầu lông A" | An calls `POST /api/matches` with `bookingId`, `capacity` = 4, `pricePerSlot` = 50000 | 201. Response has `status` = `OPEN`, `sport` = `BADMINTON`, `capacity` = 4, `joinedCount` = 1, `pricePerSlot` = 50000, `bookingStatus` = `PENDING`, `courtName` = "Sân 1", `venueName` = "Cầu lông A", `hostName` = "An". `MatchPlayer` table has exact 1 row for An with `status` = `ACTIVE` (BR-13, BR-14, UC-7 example) |
| AC-2 | An has a "Confirmed" booking 18:00–19:00 on "Sân 2" (`FOOTBALL`) | An calls `POST /api/matches` with `capacity` = 10, `pricePerSlot` = 0 | 201. `sport` = `FOOTBALL`, `bookingStatus` = `CONFIRMED`, `joinedCount` = 1, `pricePerSlot` = 0 |
| AC-3 | An already opened a match on the 20:00–21:00 booking (as in AC-1) | 10 requests from An call `POST /api/matches` on that same `bookingId` concurrently | Every request receives 409 "This booking already has a match" (7.0.E1, BR-13). DB still has only 1 match for that booking |
| AC-4 | An has bookings: "Rejected", "Expired", "Cancelled", a "Confirmed" booking 09:00–10:00 (already started), and a "Pending" booking 12:00–13:00 with confirmation deadline 09:30 still recorded as `PENDING` in DB | An opens a match on each booking | Each booking receives 409 "Matches can only be opened on pending or confirmed bookings". The last booking transitions to `EXPIRED` in DB (BR-8). No match is created |
| AC-5 | An has a "Pending" booking 20:00–21:00. Bình has a "Confirmed" `PHONE` booking 19:00–20:00 | Chi opens a match on An's booking. An opens a match on Bình's `PHONE` booking. An opens a match with a non-existent `bookingId`. An sends `capacity` = 1, `capacity` = 31, `pricePerSlot` = -1, `bookingId` = `abc`. Bình, admin, and a cookieless request call `POST /api/matches` | An's booking (when Chi calls), `PHONE` booking, and non-existent UUID receive 404 "Booking not found". `capacity` outside 2..30 returns 400 "Slot count must be between 2 and 30". Negative `pricePerSlot` returns 400 "Invalid price per slot". `abc` returns 400 "Invalid data". Bình 403, admin 403 (BR-22), no cookie 401 |
| AC-6 | An opens a badminton match on a "Pending" booking 20:00–21:00 on 20/11 ("Sân 1"). Chi opens a football match on a "Confirmed" booking 18:00–19:00 on 20/11 ("Sân 2") and a badminton match 06:00–07:00 on 21/11 (`2026-11-20T23:00:00.000Z` UTC, to test the `Asia/Ho_Chi_Minh` day boundary, BR-27) | An unauthenticated guest calls `GET /api/matches`, then filters `?sport=BADMINTON&date=2026-11-20`, then `?date=2026-11-21`, then `?date=2026-11-19` and `?date=0000-01-01` | First call returns 3 matches sorted by start time ascending (18:00 on 20/11, 20:00 on 20/11, 06:00 on 21/11). Filtering `sport=BADMINTON&date=2026-11-20` returns exact 1 match of An with `bookingStatus` = `PENDING` (does not include Chi's 06:00 on 21/11 match even though its UTC time is on 20/11). Filtering `date=2026-11-21` returns exact 1 match at 06:00 on 21/11 of Chi. Past dates (`2026-11-19`, `0000-01-01`) return `[]`. No item contains the phone number of the host or players (BR-20). With `date=2026-13-45` or `sport=TENNIS`, API returns 400 "Invalid data" |
| AC-7 | An opens a match on a "Pending" booking 20:00–21:00. Chi opens a match on a "Pending" booking 19:00–20:00 | Bình calls `POST /api/owner/bookings/<id>/confirm` for An's booking, and `POST /api/owner/bookings/<id>/reject` for Chi's booking | In `GET /api/matches`, An's match has `bookingStatus` = `CONFIRMED`. Chi's match transitions to `status` = `CANCELLED` in DB (BR-16) and is no longer in the lobby |
| AC-8 | An opens a match on a "Pending" booking 20:00–21:00, submitted at 10:00 so confirmation deadline is 12:00. Chi opens a match on a "Confirmed" booking 10:30–11:30 | Set time to 12:01. Call `GET /api/matches`, then An and Chi call `GET /api/bookings/mine` | An's booking transitions to `EXPIRED` and An's match transitions to `CANCELLED` (BR-8, BR-16). Chi's match transitions to `FINISHED` because 11:30 has passed (BR-19). `GET /api/matches` returns `[]`. An's `GET /api/bookings/mine` returns `sport` = `BADMINTON` and `match.status` = `CANCELLED`; Chi's returns `match.status` = `FINISHED` |
| AC-9 | An has two bookings with opened matches: one "Pending" 20:00–21:00, one "Confirmed" 18:00–19:00 | An calls `POST /api/bookings/<id>/cancel` on the first booking. Bình calls `POST /api/owner/bookings/<id>/cancel` on the second booking. Then An calls `GET /api/bookings/mine` | Both cancellations receive 200. Both bookings and both matches have `status` = `CANCELLED` in DB and in `GET /api/bookings/mine` (UC-6 step 4, F-009) |
| AC-10 | An opens a match on a "Pending" booking 12:00–13:00 (deadline 11:00), and opens a second match on a "Confirmed" booking 20:00–21:00. Current time is 10:00 | An calls `POST /api/matches/<id>/cancel` for each match | Both receive 200 with `status` = `CANCELLED`. Both bookings transition to `CANCELLED` with `cancelledAt` = 10:00 (UC-9, BR-17, BR-11, BR-12). The court time slots are free again |
| AC-11 | An opens a match on a "Confirmed" booking 20:00–21:00 | At 14:00:00.001 (less than 6 hours remaining), An calls `POST /api/matches/<id>/cancel` | 409 "Less than 6 hours remain before start time. Please call the owner" (9.0.E1, BR-11). Match stays `OPEN`, booking stays `CONFIRMED`. Afterwards Bình cancels the booking via `POST /api/owner/bookings/<id>/cancel`, and both the booking and the match transition to `CANCELLED` |
| AC-12 | An has a cancelled match (AC-10), a match on a "Pending" booking with passed deadline 09:30 still recorded as `PENDING` in DB, and a match on a "Confirmed" booking 08:00–09:00 that already ended. Chi has an `OPEN` match | An cancels each of their matches. An cancels Chi's match and a non-existent UUID. Bình and admin call `POST /api/matches/<id>/cancel` | An's three matches receive 409 "This match can no longer be cancelled"; the expired match transitions to `CANCELLED` with booking `EXPIRED` (BR-16), the ended match transitions to `FINISHED` (BR-19). Chi's match and the non-existent UUID receive 404 "Match not found". Bình 403, admin 403 (BR-22) |
| AC-13 | An has a "Pending" booking 20:00–21:00 (case 1), and an `OPEN` match on a "Pending" booking 18:00–19:00 (case 2) | Case 1: An calls `POST /api/matches` concurrently with Bình calling `POST /api/owner/bookings/<id>/reject`. Case 2: 10 requests from An cancel the match concurrently with 10 requests from Bình confirming the booking | No request receives 500. In case 1, if `reject` wins then there is no `OPEN` match; if opening the match wins first then after `reject` finishes both the booking (`REJECTED`) and the match (`CANCELLED`) are closed (BR-13, BR-16). In case 2, exact 1 side wins: either the match and booking are both `CANCELLED`, or the booking is `CONFIRMED` and the match stays `OPEN` |
| AC-14 | The migration for F-011 has run | SQL statements insert a `Match` with `capacity` = 1, `capacity` = 31, `pricePerSlot` = -1, `joinedCount` = 5 when `capacity` = 4, or insert a second `Match` row with the same `bookingId` | The first four statements receive SQLSTATE `23514` (`CHECK`). The last statement receives `23505` (`UNIQUE`) |
| AC-15 | Web: An's `MyBookings` receives a "Pending" booking with no match, and a "Confirmed" booking (8 hours remaining) with an `OPEN` match (4 slots, 1 player, 50,000 VND/slot) | An clicks "Open match" on the first booking, enters slot count `4` and price per slot `50000`, and clicks "Create match". Then on the second booking, An clicks "Cancel match" and then "Confirm cancel match" | When opening the match: web calls `POST /api/matches`, the first booking row shows "Open match · 1/4 slots · 50,000 VND/slot" and the "Cancel match" button. When cancelling the match: web calls `POST /api/matches/<id>/cancel`, the second row transitions to booking status "Cancelled" and match status "Cancelled" |
| AC-16 | Web: open the app as an unauthenticated guest and as `USER` | View the "Lobby" section, select sport "Badminton" and date `2026-11-20` | The "Lobby" section shows the match list from `GET /api/matches`, including venue name, court name, time, sport, slot count (`1/4 slots`), price per slot (`50,000 VND/slot`), host name, and the "Unconfirmed" or "Confirmed" label. When filtering by sport and date, web calls `GET /api/matches?sport=BADMINTON&date=2026-11-20`. When there are no matches, the `role="status"` region shows "No open matches yet" |

## Contract

Zod in `packages/shared/src/match.ts` (new) and `packages/shared/src/booking.ts` is the single source of truth. To avoid circular imports (`no-circular` in `.dependency-cruiser.cjs`), `MatchStatus` and `MatchSummary` are declared in `booking.ts` and re-exported by `match.ts`.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `MatchStatus` | new | — | `z.enum(['OPEN', 'FULL', 'CANCELLED', 'FINISHED'])` |
| `MatchPlayerStatus` | new | — | `z.enum(['ACTIVE', 'LEFT'])` |
| `CreateMatchRequest` | new | `{ bookingId: z.uuid(), capacity: z.int().min(2).max(30), pricePerSlot: z.int().min(0).max(10_000_000) }`. Strict | — |
| `MatchLobbyQuery` | new | `{ sport?: Sport, date?: z.iso.date() }`. Strict | — |
| `MatchSummary` | new | — | `{ id, status: MatchStatus, capacity, joinedCount, pricePerSlot }`. Step 2 attaches it to `MyBookingView` (`sport: Sport`, `match: MatchSummary.nullable()`) |
| `MatchView` | new | — | `{ id, bookingId, hostId, hostName, sport, capacity, joinedCount, pricePerSlot, status: MatchStatus, bookingStatus: BookingStatus, startAt, endAt, courtName, venueName, venueAddress, createdAt }`. Does not contain phone numbers (BR-20) |
| `POST /api/matches` | new | `CreateMatchRequest`. Role `USER` | 201 `MatchView`. 400 error messages from AC-5. 401, 403 (BR-22). 404 "Booking not found" when booking does not exist, does not belong to caller, or `source` = `PHONE`. 409 "This booking already has a match" (BR-13). 409 "Matches can only be opened on pending or confirmed bookings". 409 "Request is being processed, please try again" on `40P01`/`P2034` |
| `GET /api/matches` | new, public | `MatchLobbyQuery` | 200 `MatchView[]` including only matches with `status` = `OPEN` and `Booking.startAt` > now, sorted by `Booking.startAt` ascending, then `id` ascending. When `date` is provided, filters `Booking.startAt` in `[startOfDayVN(date), startOfDayVN(date) + 24h)` in `Asia/Ho_Chi_Minh` (BR-27); if `startOfDayVN(date) + 24h <= now`, returns `[]` immediately without querying DB (avoids driver error with year `0000`). Before reading, runs `expire` (BR-8, BR-16) then `finish` (BR-19), retries once on `isDeadlock`, and returns 409 "Request is being processed, please try again" if the second attempt is still `40P01`/`P2034`. 400 "Invalid data" on invalid query |
| `POST /api/matches/:id/cancel` | new | — | 200 `MatchView` with `status` = `CANCELLED` and `bookingStatus` = `CANCELLED`. 400 when `:id` is not a UUID. 401, 403 (not `USER`). 404 "Match not found" when match does not exist or `hostId` differs from caller. 409 `CALL_OWNER_MESSAGE` when `CONFIRMED` booking has less than 6 hours remaining (BR-11). 409 "This match can no longer be cancelled" in all other non-cancellable cases. 409 "Request is being processed, please try again" on `40P01`/`P2034` |
| `GET /api/bookings/mine` | changed | — | `MyBookingView` adds `sport: Sport` and `match: MatchSummary \| null`. Before reading, runs `expire` (BR-8, BR-16) then `finish` (BR-19) for the caller's bookings, retries once on `isDeadlock`, and returns 409 if the second attempt is still `40P01`/`P2034` |
| `POST /api/bookings/:id/cancel`, `POST /api/owner/bookings/:id/cancel`, `POST /api/owner/bookings/:id/reject` | changed | — | In the same transaction after locking `Court`, transitions the match linked to the booking (if `OPEN` or `FULL`) to `CANCELLED` (BR-16, UC-6 step 4) |

In `POST /api/matches` and `POST /api/matches/:id/cancel`, the ownership check (404 when not belonging to caller) runs **before** the `expire` and `finish` steps, so a stranger cannot write state to someone else's booking/match. The 409 errors (booking is no longer `PENDING`/`CONFIRMED`, match is no longer `OPEN`/`FULL`, or less than 6 hours remain) are thrown **after** the transaction commits, so the `EXPIRED`, `CANCELLED` (due to expiration), or `FINISHED` status written in the previous step is kept in DB (AC-4, AC-12), like `decide` and `cancelUnderLock` in `BookingsService`.

Lock order for every `Match` write route:

| Route | Lock |
|---|---|
| Host opens match (`POST /api/matches`) | `Venue` (`FOR SHARE`), `Court` (`FOR UPDATE`), check booking owner (404), run `expire` for booking, then insert `Match` and `MatchPlayer` |
| Host cancels match (`POST /api/matches/:id/cancel`) | `Venue` (`FOR SHARE`), `Court` (`FOR UPDATE`), check `hostId` (404), run `expire` and `finish` for match, then update `Booking` and `Match` |
| User / owner cancels booking, owner rejects booking | `Venue` (`FOR SHARE`), `Court` (`FOR UPDATE`), update `Booking`, then update `Match` |
| `EXPIRE` command (`BookingsService.expire`) | Lock `Booking` rows in `id` order (`ORDER BY id FOR UPDATE`), then lock and update `Match` rows of the newly `EXPIRED` bookings in `id` order (`ORDER BY id FOR UPDATE`) in the same SQL CTE |
| `FINISH` command (`finishPastMatches`) | Lock and update `OPEN`/`FULL` `Match` rows with `Booking.status = 'CONFIRMED'` and `Booking.endAt <= now` in `Match.id` order (`ORDER BY m.id FOR UPDATE`) |

Every route that affects a court goes through locking `Venue` (`FOR SHARE`) then `Court` (`FOR UPDATE`) before touching `Booking` and `Match`. No route locks `Match` before `Booking` or `Court`, and multi-row update commands (`expire`, `finish`) always lock in ascending `id` order. Error `40P01` or `P2034` turns into 409 "Request is being processed, please try again" via `isDeadlock`.

## Data

| Table | Change | Migration step |
|---|---|---|
| enum `MatchStatus`, `MatchPlayerStatus` | new: `MatchStatus` (`OPEN`, `FULL`, `CANCELLED`, `FINISHED`), `MatchPlayerStatus` (`ACTIVE`, `LEFT`) per data dictionary | expand |
| `Match` | new: `id` uuid v7 PK, `bookingId` uuid unique FK -> `Booking(id)`, `hostId` uuid FK -> `User(id)`, `sport` `Sport`, `capacity` int, `pricePerSlot` int, `status` `MatchStatus` default `OPEN`, `joinedCount` int, `createdAt` timestamptz(3). `CHECK ("capacity" >= 2 AND "capacity" <= 30 AND "pricePerSlot" >= 0 AND "pricePerSlot" <= 10000000 AND "joinedCount" >= 0 AND "joinedCount" <= "capacity")`. Index `(status, sport)` and `(hostId)` | expand |
| `MatchPlayer` | new: `matchId` uuid FK -> `Match(id)`, `userId` uuid FK -> `User(id)`, `status` `MatchPlayerStatus`, `joinedAt` timestamptz(3), `leftAt` timestamptz(3) null. PK `(matchId, userId)`, index `(userId, status)` | expand |

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract and schema: `packages/shared/src/match.ts`, `MatchStatus` and `MatchSummary` in `booking.ts`, Prisma `Match` and `MatchPlayer`, migration with `CHECK`, `PROGRESS.md` | `packages/shared/src/match.ts`, `packages/shared/src/match.test.ts`, `packages/shared/src/booking.ts`, `packages/shared/src/index.ts`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/`, `apps/api/prisma/migration.test.ts`, `PROGRESS.md`, this brief file | Zod tests for `CreateMatchRequest`, `MatchLobbyQuery`, `MatchView`, `MatchSummary`. AC-14 in `migration.test.ts` on real Postgres. Review with a fresh session and skill `rule-review` |
| 2 | Server: extend `MyBookingView` (`sport`, `match`), `matches` module (`POST /api/matches`, `GET /api/matches`, `POST /api/matches/:id/cancel`), cascading cancellation and `finish` in `BookingsService`, `PROGRESS.md` | `packages/shared/src/booking.ts`, `packages/shared/src/booking.test.ts`, `apps/api/src/modules/matches/` (new), `apps/api/src/modules/bookings/`, `apps/api/src/app.module.ts`, `PROGRESS.md` | AC-1 through AC-13 in `matches.e2e.test.ts` and `cancel-bookings.e2e.test.ts`. Review with a fresh session and skill `rule-review` |
| 3 | Screens: open and cancel match in `MyBookings`, "Lobby" section for guests and users, `PROGRESS.md` | `apps/web/src/features/matches/` (new), `apps/web/src/features/bookings/`, `apps/web/src/app/App.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-15 in `MyBookings.test.tsx`, AC-16 in `Lobby.test.tsx` and `App.test.tsx` |

## Edit boundaries

- May edit: the paths in the Build order table.
- Leave unchanged without approval: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, `apps/api/src/modules/auth/`, `apps/api/src/modules/admin/`, `apps/api/src/modules/venues/`, `apps/api/src/modules/database/`, `apps/web/src/features/admin/`, `apps/web/src/features/auth/`, `apps/web/src/features/venues/`, the files in `docs/en/requirements/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: opening a match at the same time the owner rejects the booking, or host cancelling a match at the same time the owner confirms | `MatchesService`, `BookingsService` | Same lock order `Venue` (`FOR SHARE`) -> `Court` (`FOR UPDATE`) -> `Booking` -> `Match`. Check 404 before `expire`/`finish` and throw 409 after commit. AC-13 runs on real Postgres. Review with a fresh session and skill `rule-review` |
| Deadlock (`40P01`) when `expire` and `finish` update multiple rows at the same time as a route holding a `Court` lock | `BookingsService.expire`, `finishPastMatches`, `GET /api/matches`, `mine` | Lock rows in ascending `id` order (`ORDER BY id FOR UPDATE`). Retry once on `isDeadlock`, return 409 on second attempt. AC-8, AC-13 |
| Orphan match when booking expires, is rejected, or is cancelled | `BookingsService.expire`, `decide`, `cancelOwn`, `cancelAsOwner` | CTE in `expire` and update `Match` in the same transaction of `decide` and `cancelUnderLock`. AC-7, AC-8, AC-9 |
| Match on an unconfirmed booking marked `FINISHED` instead of `CANCELLED` after end time passes | `GET /api/matches`, `mine`, `cancel` | Always run `expire` before the `FINISHED` transition step, and only transition to `FINISHED` when `Booking.status` = `CONFIRMED`. AC-8 |
| Timezone mismatch when filtering lobby date (BR-27) or driver error with year `0000` | `GET /api/matches` | Compute day window using `startOfDayVN(date)` and return `[]` immediately when the date has passed. AC-6 tests a match at 06:00 AM `Asia/Ho_Chi_Minh` (`23:00Z` previous day) |
| Phone number exposure of host or players in public lobby (BR-20) | `GET /api/matches`, `MatchView` | `MatchView` has no phone number field; query selects only `User.name`. AC-6. Review with a fresh session and skill `rule-review` |
| Data constraints of `Match` and `MatchPlayer` | Migration SQL | `CHECK` constraints for `capacity` (2..30), `pricePerSlot` (0..10,000,000), `joinedCount` (0..`capacity`), and `UNIQUE(bookingId)`. AC-14 |

## Assumptions

- Match sport (`Match.sport`) is taken directly from `Court.sport` of the booking's court (per `data-dictionary.md`), so the host does not have to select the sport again when opening a match.
- Unauthenticated guests can also view the lobby list (`GET /api/matches`), like viewing available slots in F-008. Login is only required when clicking to join a match (in F-012).
- Price per slot (`pricePerSlot`) is from `0` to `10,000,000` VND (same 10,000,000 VND cap as court price in F-003). `0` is allowed to support free friendly matches.
- When a `CONFIRMED` booking has less than 6 hours remaining, the host cannot cancel the match in the app (9.0.E1, BR-11) and must call the owner; when the owner cancels the booking via the F-009 route, the match cancels automatically.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Can unauthenticated guests view the "Lobby" section? Finalized on 18/10/2026: unauthenticated guests can view the "Lobby" list (like the "Available slots" section in F-008) | You | no |
| Is price per slot (`pricePerSlot`) allowed to be `0`? Finalized on 18/10/2026: per `data-dictionary.md` ("0 or more", max 10,000,000) | You | no |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
