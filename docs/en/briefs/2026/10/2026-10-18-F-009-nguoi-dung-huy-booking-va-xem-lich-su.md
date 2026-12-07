---
style: ste80
lang: en
---

# F-009: User cancels booking and views history

Status: accepted (review round 2, pull request #59)
Source:

- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`:
  - UC-6 in the use case table: "View request status, cancel booking, view booking history".
  - Booking status section: "Users cancel a confirmed booking themselves up to 6 hours before kickoff. Later than that, they must call the owner".
  - Permissions section: "Admin does not confirm and does not cancel bookings".
  - Acceptance UC-6, and Assumptions: "Users can cancel a 'Pending' request at any time".
- `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-6 (6.0, 6.0.E1).
- `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-1, BR-8, BR-11, BR-12, BR-22, BR-23.
- `docs/en/requirements/2026/10/2026-10-16-models.md` Figure 7 and Figure 9 (booking cancellation decision tree).
- Brief `F-007-chu-san-nhap-booking-khach-goi-dien.md`: non-goal "owner cancels `APP` booking".

## Goal

Users view their booking history, including cancelled bookings, and cancel a booking themselves when the rules allow it. When the rules do not allow it, users call the owner, and the owner can cancel an `APP` booking. Verify with the intake example: a 20:00–21:00 booking can be cancelled at 13:00, and the app tells the user to call the owner when cancelling at 15:00.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Cancel the match linked to the booking (UC-6 step 4, models.md Figure 8) | The `Match` table does not exist yet. UC-7 through UC-9 are not built yet | Brief for UC-7. That brief adds match cancellation to both cancel routes of this slice, in the same transaction |
| Notify the owner when a user cancels, and notify the user when an owner cancels | UC-14 is not built yet, and UC-14's event list has no cancellation event | When you add cancellation events to UC-14 (see Open questions) |
| History pagination | Pilot scale: one user has a few dozen bookings | When one user has more than 100 bookings |
| Filter or search in history | Short list, sorted newest first | When requested |
| Record who cancelled (booker or owner) | `Booking` does not have this column yet, and the intake does not need it | When UC-12 needs cancellation rate by canceller |
| Owner cancels a "Pending" request | The owner already has the "Reject" button (UC-4) | — |
| Refunds | The first version takes no payment | — |

## Acceptance criteria

Shared data: each test recreates this data before running, like `apps/api/src/modules/bookings/phone-bookings.e2e.test.ts`.

Data:

- Admin (`0900000000`).
- Owner "Bình" (`0912345678`) manages "Cầu lông A" (phone number `0911111111`): opens 06:00, closes 23:00, has "Sân 1" and "Sân 2".
- Owner "Dũng" (`0912345679`) manages "Cầu lông B" with "Sân 1".
- Users "An" (`0901234567`) and "Chi" (`0901234568`).
- Current time is 20/11/2026 10:00 `Asia/Ho_Chi_Minh`, unless a row states another time. All times below are on 20/11/2026.
- Tests use a fake `Clock` to change the time.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | An has a "Pending" booking 20:00–21:00 on "Sân 1" | An calls `POST /api/bookings/<id>/cancel`. Then Chi sends a request for "Sân 1", 20:00–21:00 | Cancellation: 200. `status` = `CANCELLED`, `cancelledAt` = 20/11/2026 10:00, `courtName` = "Sân 1", `venueName` = "Cầu lông A", `venuePhone` = `0911111111`. Chi's request receives 201: that slot is free again (POST-6, BR-12) |
| AC-2 | An has a "Pending" booking 12:00–13:00, submitted at 09:30, so the confirmation deadline is 11:00 | An cancels that booking at 10:00, 2 hours before start time | 200. `status` = `CANCELLED`. A "Pending" booking can be cancelled at any time before start time, with no 6-hour cutoff (BR-12) |
| AC-3 | An has a "Confirmed" booking 20:00–21:00. Current time is 13:00 | An cancels that booking | 200. `status` = `CANCELLED`, `cancelledAt` = 13:00. 7 hours remain, so cancellation is allowed (BR-11, intake example) |
| AC-4 | An has a "Confirmed" booking 20:00–21:00. Current time is 15:00 | An cancels that booking | 409 "Less than 6 hours remain before start time. Please call the owner" (6.0.E1, intake example). `status` stays `CONFIRMED`, `cancelledAt` = null |
| AC-5 | An has two "Confirmed" bookings 20:00–21:00: one on "Sân 1", one on "Sân 2" | At 14:00:00.000 An cancels the "Sân 1" booking. At 14:00:00.001 An cancels the "Sân 2" booking | The "Sân 1" booking receives 200: exactly 6 hours remaining can be cancelled. The "Sân 2" booking receives 409 "Less than 6 hours remain before start time. Please call the owner" (BR-11). `userCancelDecision` in `packages/shared` gives the same result at those two timestamps |
| AC-6 | An has bookings: "Rejected", "Expired", "Cancelled", a "Confirmed" booking 09:00–10:30 (start time has passed), and a "Pending" booking 12:00–13:00 with confirmation deadline 09:30 still recorded as `PENDING` in DB | An cancels each booking | Each booking receives 409 "This booking can no longer be cancelled". The last booking transitions to `EXPIRED` in DB (BR-8). No booking changes, except the last one. Cancelling the "Cancelled" booking a second time receives the same error message |
| AC-7 | An has a "Pending" booking. Bình has a "Confirmed" `PHONE` booking. Also Chi, Bình, admin, and a request without a cookie | Chi cancels An's booking. An cancels Bình's `PHONE` booking. An cancels a non-existent UUID. An cancels `abc`. Bình, admin, and the cookieless request call `POST /api/bookings/<id>/cancel` | Chi receives 404 "Booking not found". An cancelling Bình's `PHONE` booking receives 404 "Booking not found". Non-existent UUID receives 404. `abc` receives 400 "Invalid data". Bình 403, admin 403 (BR-22), no cookie 401. No booking changes |
| AC-8 | An has two "Confirmed" bookings on Bình's "Sân 1": 15:00–16:00 and 20:00–21:00. Current time is 10:00 | Bình calls `POST /api/owner/bookings/<id>/cancel` for each booking | Both receive 200. `status` = `CANCELLED`, `cancelledAt` = 10:00. The owner can cancel an `APP` booking up to start time, with no 6-hour cutoff: users call the owner for late cancellations (6.0.E1) |
| AC-9 | Five `APP` bookings. Four bookings on Bình's courts: an unexpired "Pending", a "Pending" with confirmation deadline 09:30 already passed still recorded as `PENDING` in DB, a "Rejected", and a "Confirmed" 09:00–10:30. The fifth booking is "Confirmed" on Dũng's court | Bình cancels each booking | The unexpired "Pending" booking receives 409 "Request is pending confirmation. Please reject this request". The expired, "Rejected", and already-started "Confirmed" bookings receive 409 "This booking can no longer be cancelled". The expired booking becomes `EXPIRED` in DB. Dũng's booking receives 404 "Booking not found" (BR-23), and does not change. Admin calling this route receives 403 (BR-22). No other booking changes |
| AC-10 | An has 4 bookings, created at 08:00, 08:10, 08:20, 08:30. Statuses: "Cancelled", "Pending" with deadline 09:30 already passed still recorded as `PENDING` in DB, "Confirmed", "Rejected". Chi has 1 booking. Bình has 1 `PHONE` booking | An calls `GET /api/bookings/mine`. Then Bình, admin, and a cookieless request call that route | An receives exact 4 bookings, newest first (created at 08:30 first). Each booking has `courtName`, `venueName`, `venuePhone`, `status`, `cancelledAt`. The expired booking shows `EXPIRED`, and DB records `EXPIRED`. Neither Chi's nor Bình's booking is included. Bình 403, admin 403, no cookie 401 |
| AC-11 | An has a "Confirmed" booking 20:00–21:00 | 20 requests from An cancel that booking, sent concurrently | Exactly 1 request receives 200. 19 requests receive 409 "This booking can no longer be cancelled". No request receives 500. `cancelledAt` has a single value |
| AC-12 | An has a "Pending" booking 12:00–13:00 with confirmation deadline 11:00. Current time is 10:00 | 10 cancel requests from An and 10 confirm requests from Bình, sent concurrently | Exactly 1 request receives 200. All other requests receive 409. No request receives 500. If a confirm wins, the booking is `CONFIRMED` and the cancel requests receive 409 "Less than 6 hours remain before start time. Please call the owner". If a cancel wins, the booking is `CANCELLED` |
| AC-13 | An has a "Confirmed" booking 20:00–21:00 on "Sân 1" | An cancels that booking, and concurrently 10 requests from Chi and 10 requests from Bình (entering a `PHONE` booking) book "Sân 1", 20:00–21:00 | No request receives 500. An's booking is `CANCELLED`. DB has at most 1 "Pending" or "Confirmed" booking on 20:00–21:00 (BR-1). Booking requests receive 201 or 409 "This time slot was just booked" |
| AC-14 | Service receives a transaction aborted by Postgres with `40P01` (or `P2034`) on the user cancel route, the owner cancel route, and `mine` | Call each route | Both cancel routes return 409 "Request is being processed, please try again", not 500, and go through `isDeadlock`. `mine` retries `EXPIRE` once, then returns 409 with the same message when the second attempt is also aborted |
| AC-15 | Web: `MyBookings` receives 5 bookings from API: "Pending", "Confirmed", "Rejected", "Expired", "Cancelled" | Open the user page | Each row shows "Cầu lông A · Sân 1", date, time, price, and status label (`STATUS_LABEL`). Order matches the API. The "Cancelled" row has `data-status="CANCELLED"`. When API returns an empty list, the page shows "You have no bookings yet" |
| AC-16 | Web: the list has a "Pending" booking before start time and a "Confirmed" booking with 7 hours remaining | User clicks "Cancel" on the "Confirmed" booking, then clicks "Confirm cancel" | Clicking "Cancel" shows "Confirm cancel" and "Keep booking", without calling the API. Clicking "Confirm cancel" calls `POST /api/bookings/<id>/cancel`. That row stays in the list with label "Cancelled", with no buttons. Focus moves to the new label. Clicking "Keep booking" returns focus to the "Cancel" button and does not call the API |
| AC-17 | Web: the list has a "Confirmed" booking with 5 hours remaining, plus "Rejected", "Expired", "Cancelled", and already-started "Confirmed" bookings | Open the user page | The booking with 5 hours remaining has no "Cancel" button. That row shows "Less than 6 hours remain before start time. Please call the owner" (`CALL_OWNER_MESSAGE` constant from `packages/shared`, same string as API) and a "Call owner" link with `href` `tel:0911111111` (6.0.E1). The other four bookings have no "Cancel" button and no call link |
| AC-18 | Web: API returns 409 "This booking can no longer be cancelled" when the user confirms cancellation | User clicks "Confirm cancel" | The page shows that error message with `role="alert"`. Web reloads the list from `GET /api/bookings/mine` and the row shows the server's new status |
| AC-19 | Web: the owner's "Confirmed bookings" list receives an `APP` booking before start time (3 hours remaining) and a `PHONE` booking before start time | Owner clicks "Cancel" on the `APP` booking, then clicks "Confirm cancel" | Both bookings have a "Cancel" button. Web calls `POST /api/owner/bookings/<id>/cancel`. The `APP` row stays with label "Cancelled". The `PHONE` row does not change. F-007 AC-18 test updates accordingly: an `APP` booking before start time now has a "Cancel" button |

## Contract

Zod in `packages/shared/src/booking.ts` is the single source of truth. Pure functions live in `packages/shared/src/booking-time.ts`, next to `confirmDeadline`.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `MyBookingView` | new | — | `BookingView` plus `courtName` (string), `venueName` (string), `venuePhone` (`Phone`). `venuePhone` is the venue's public number, like `VenueView.phone`. Only the booker sees this view |
| `CALL_OWNER_MESSAGE` | new | — | String constant "Less than 6 hours remain before start time. Please call the owner". Shared by API and web |
| `userCancelDecision(booking, now)` | new | `booking`: `{ status, startAt }`. `now`: timestamp | `'ALLOW'` when `status` = `PENDING` and `startAt` > `now` (BR-12), or when `status` = `CONFIRMED` and `startAt` − `now` ≥ 6 hours (BR-11). `'CALL_OWNER'` when `status` = `CONFIRMED`, `startAt` > `now`, and less than 6 hours remain. `'NONE'` in all other cases. Both server and web use this function to choose the error message and buttons |
| `GET /api/bookings/mine` | changed | — | 200 `MyBookingView[]`, sorted by `createdAt` descending, then `id` descending. Only bookings where `createdById` is the caller. Runs `EXPIRE` for the caller's expired requests before reading (BR-8). Adds `@Roles('USER')`: 403 for `OWNER` and `ADMIN`, 401 when unauthenticated |
| `POST /api/bookings/:id/cancel` | new | — | 200 `MyBookingView` with `status` = `CANCELLED`. 400 "Invalid data" when `:id` is not a UUID (`Id` pipe). 401. 403 when not `USER` (BR-22). 404 "Booking not found" when booking does not exist, does not belong to caller, or `source` = `PHONE`. 409 "Less than 6 hours remain before start time. Please call the owner" when decision is `CALL_OWNER`. 409 "This booking can no longer be cancelled" when decision is `NONE`. 409 "Request is being processed, please try again" on `40P01` or `P2034` |
| `POST /api/owner/bookings/:id/cancel` | changed | — | 200 `BookingView` with `status` = `CANCELLED` for a "Confirmed" booking at the caller's venue, any `source`, when `startAt` > now. Removes error "Only bookings you entered for phone customers can be cancelled". 409 "Request is pending confirmation. Please reject this request" when `status` = `PENDING` after `EXPIRE`. 409 "This booking can no longer be cancelled" in all other cases. 409 "Request is being processed, please try again" on `40P01` or `P2034`. Codes 400, 401, 403, 404 as in F-007 |

Order of operations in `POST /api/bookings/:id/cancel`. Steps 2 through 7 run in a single transaction. The transaction does not throw 409, because an error rolls back the `EXPIRE` step:

1. Validate UUID. Read the booking's `courtId`. Not found: 404.
2. Lock the court's `Venue` row (`FOR SHARE`), like `lockVenueOf`.
3. Lock the `Court` row (`FOR UPDATE`).
4. Read the booking. Booking does not belong to caller (`createdById`), or `source` = `PHONE`: 404. This step comes before `EXPIRE`, so a stranger cannot write anything to someone else's booking, like `decide`.
5. Transition this booking to `EXPIRED` if it is `PENDING` and past its deadline (BR-8).
6. One conditional `updateMany`: `id`, `createdById` = caller, `source` = `APP`, `startAt` > now, and (`status` = `PENDING`, or `status` = `CONFIRMED` and `startAt` ≥ now + 6 hours). Sets `status` = `CANCELLED` and `cancelledAt` = now. One statement decides, so two concurrent cancellations cannot both win.
7. Transaction returns `{ count, booking }`: affected row count and re-read booking.

After the transaction commits, when `count` = 0, `userCancelDecision` picks 409 `CALL_OWNER` or 409 `NONE`. This keeps the `EXPIRED` written by step 5, like `decide` ("The answer comes after the commit").

Wrap the entire transaction in `try/catch`. Error `40P01` or `P2034` aborts the transaction without committing. `catch` turns that error into 409 "Request is being processed, please try again", via `isDeadlock`, like `decide`.

`POST /api/owner/bookings/:id/cancel` changes as follows:

- Add `Court` lock (`FOR UPDATE`) after `Venue` lock.
- Check venue ownership (404) before `EXPIRE`, then add the `EXPIRE` step for the booking.
- Change `updateMany` condition from `source` = `PHONE` to any `source`.
- Choose the 409 status after commit, like the user route. The `EXPIRE` update stays when the route returns 409 (AC-9).
- Keep the rest as in F-007.

Lock order of all routes after this slice:

| Route | Locks |
|---|---|
| User cancels booking (new) | `Venue` (`FOR SHARE`), `Court` (`FOR UPDATE`), then `Booking` row (`UPDATE`) |
| Owner cancels booking (changed) | `Venue` (`FOR SHARE`), `Court` (`FOR UPDATE`), then `Booking` row (`UPDATE`) |
| Owner confirms or rejects | `Venue` (`FOR SHARE`), `Court` (`FOR UPDATE`), then `Booking` row (`UPDATE`) |
| Owner enters booking | `Venue` (`FOR SHARE`), then `Court` (`FOR UPDATE`) |
| User submits request | `Court` (`FOR UPDATE`). Reads `Venue` without lock |
| `mine` and owner list (`EXPIRE` command) | `Booking` rows in `id` order (`FOR UPDATE`) |
| Owner updates price (F-005) | `Venue` (`FOR SHARE`), then `Court` (`UPDATE`) |
| Owner updates hours (F-005) | `Venue` (`FOR UPDATE`) |
| Admin updates venue | `Venue` (`FOR UPDATE`), then `User` (`FOR SHARE`) when changing owner |
| Admin updates court | `Court` (`UPDATE`) |

No route locks `Court` or `Booking` before locking `Venue`, so there is no wait cycle among routes with this order. One rare cycle remains: `EXPIRE` in `mine` or in the list locks multiple `Booking` rows, while another route holds the `Court` lock and waits on one of those rows. `40P01` from this cycle turns into 409, or `EXPIRE` retries once (AC-14). AC-11, AC-12, and AC-13 run on real Postgres.

## Data

| Table | Change | Migration step |
|---|---|---|
| — | No schema change. `Booking.cancelledAt`, `source`, `createdById` already exist from F-002 and F-007. `Court.name`, `Venue.name`, `Venue.phone` already exist | — |

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract and API: `MyBookingView`, `userCancelDecision`, `mine` with `@Roles('USER')` and `EXPIRE`, `POST /api/bookings/:id/cancel`, update owner cancel route, `PROGRESS.md`, this brief with Status: accepted | `packages/shared/src/booking.ts`, `packages/shared/src/booking-time.ts`, `packages/shared/src/booking-time.test.ts`, `packages/shared/src/booking.test.ts`, `apps/api/src/modules/bookings/` (including new test file `cancel-bookings.e2e.test.ts`), `PROGRESS.md`, this brief file | AC-1 through AC-14. Update F-007 AC-10 test (`phone-bookings.e2e.test.ts`) so a "Pending" `APP` booking receives the new error message. Other existing tests still pass. Review in a fresh session with skill `rule-review` |
| 2 | Screens: `MyBookings` has venue name, court name, cancel button, and "Call owner" row. Owner's "Confirmed bookings" has "Cancel" button for `APP` bookings before start time. `PROGRESS.md` | `apps/web/src/features/bookings/`, `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-15 through AC-19 |

Web screens:

- `MyBookings` changes its data type to `MyBookingView`. Each row shows "Venue name · Court name" in addition to date, time, price, and status.
- The user's "Cancel" button only shows when `userCancelDecision` returns `ALLOW`. When `CALL_OWNER`, the row shows the instruction text and a `tel:` link. When `NONE`, the row shows nothing extra.
- The "Cancel" button asks for confirmation with "Confirm cancel" and "Keep booking", like `PhoneBookings`. Both lists may share a small component in `apps/web/src/features/bookings/`.
- After cancelling, the row updates in place. When the API returns 409, the page reloads the list.
- The owner sees the "Cancel" button for every "Confirmed" booking before start time, including `APP`. `APP` rows show the booker's name and phone number, as they do now (BR-20).
- Screen stays usable at 390px width.

## Edit boundaries

- May edit: the paths in the Build order table, `pnpm-lock.yaml` if needed.
- Leave unchanged without approval: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, `apps/api/prisma/`, `apps/api/src/modules/auth/`, `apps/api/src/modules/admin/`, `apps/api/src/modules/venues/`, `apps/api/src/modules/database/`, `apps/web/src/features/venues/`, `apps/web/src/features/admin/`, `apps/web/src/components/`, files in `docs/en/requirements/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: concurrent cancels, cancel with confirm, cancel with re-booking the same slot | Both cancel routes, `decide`, `insertUnderLock` | Lock order `Venue`, `Court`, `Booking` in all routes. One conditional `updateMany` decides. EXCLUDE is the final guard for BR-1. AC-11, AC-12, AC-13. Review in a fresh session with skill `rule-review` |
| Deadlock: `EXPIRE` in `mine` against a route holding the `Court` lock | `mine`, `forOwner`, `insertUnderLock` | `EXPIRE` locks rows in `id` order. `40P01` or `P2034` turns into 409 via `isDeadlock`, or retries once. AC-14. Review in a fresh session |
| 6-hour rule: off-by-one boundary lets user cancel late or blocks early cancel | `updateMany`, `userCancelDecision` | One pure function shared by server and web. Test boundaries 14:00:00.000 and 14:00:00.001 (AC-5). Review in a fresh session |
| Authorization: user cancels another user's booking or `PHONE` booking, owner cancels another venue's booking, admin cancels (BR-22, BR-23) | Both cancel routes, `mine` | `createdById`, `source`, and venue ownership checks in `updateMany`. 404 hides whether id exists. `@Roles`. AC-7, AC-9, AC-10 |
| Personal data: `venuePhone` in `MyBookingView` | `mine`, cancel | Public venue number. View does not contain other users' phone numbers. AC-10 |

## Assumptions

- The owner can cancel a "Confirmed" `APP` booking up to exact start time, with no 6-hour cutoff. The intake requires late cancellers to "call the owner" (6.0.E1), so the owner must be able to cancel. The intake Permissions table has no "cancel booking" row for the owner. Brief F-007 already allowed the owner to cancel `PHONE` bookings under the same rule.
- The owner does not cancel "Pending" requests. The owner rejects those requests (UC-4).
- The user can cancel a "Pending" booking up to exact start time. The confirmation deadline (BR-7) always passes before start time, so an overdue request has already become "Expired" and cannot be cancelled.
- Cancel routes run `EXPIRE` first, like `decide`. Users cannot cancel a request that the server already considers "Expired".
- An already-started "Confirmed" booking has decision `NONE`: no call link is shown. Figure 9 of models.md routes this case to "call the owner" as well. This brief differs from Figure 9 because the owner cannot cancel after start time either.
- The 6-hour cutoff is inclusive: exactly 6 hours remaining can be cancelled. BR-11 says "6 hours or more".
- `GET /api/bookings/mine` is for the `USER` role only. Owners can no longer call this route, so `PHONE` bookings entered by the owner do not appear there. This question was open from brief F-007. Owners view `PHONE` bookings in "Confirmed bookings".
- History is sorted by `createdAt` descending, then `id` descending. That is "newest first" from 6.0 step 2. History has no row limit.
- The `mine` route writes data (`EXPIRE` command) just like the owner list. This keeps a single source of truth for the "Expired" status without needing a background job.
- The "Call owner" link uses `Venue.phone`. The court's owner is the one who answers the call (UC-2).

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Should the owner receive a notification when a user cancels, and should the user receive a notification when the owner cancels? UC-14's event list does not have cancellation events yet | You, when building UC-14 | no |
| Should the owner be able to cancel a "Confirmed" `APP` booking after start time, so UC-12 metrics are complete? This brief does not allow it | You, when building UC-12 | no |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
