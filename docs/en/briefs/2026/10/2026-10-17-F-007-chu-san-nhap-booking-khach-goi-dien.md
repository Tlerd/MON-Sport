---
style: ste80
lang: en
---

# F-007: Venue owner enters booking for phone customer

Status: accepted (review round 2, pull request #38)
Source: intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`: UC-5, Booking status section ("A booking that the venue owner enters for a phone customer is in 'Confirmed' status immediately"), Overlap blocking section, Acceptance UC-5, Assumptions (customer name and phone number are optional, launch order UC-2 to UC-6). `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-5 (5.0, 5.0.E1). `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-1, BR-2, BR-3, BR-5, BR-10, BR-20, BR-22, BR-23. Step 1 starts after F-005 step 2 (pull request #37) merges, because both rewrite `PROGRESS.md`.

## Goal

The venue owner enters the time slot that a customer booked by phone, so the schedule in the app matches the real schedule. Verify with the intake example: a customer calls to book 17:00–18:00. The venue owner enters that booking, and the booking is in "Confirmed" status immediately.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| User cancels booking and views history (UC-6) | Separate brief, to keep each brief under 3 pull requests | Brief F-009 |
| Venue owner cancels a user's `APP` booking (user calls venue owner for a late cancellation, UC-6 6.0.E1) | The intake assigns this to the venue owner: a late canceller "must call the venue owner". This belongs to UC-6, so do it with UC-6 | Brief F-009. Until then, this slice's cancel route returns 409 for `APP` bookings |
| Edit an entered booking (change time, court, or customer name) | The venue owner cancels and re-enters it. Fewer actions and fewer states | When pilot venue owners need it |
| Weekly recurring booking | Intake, Out of scope (cut B3) | — |
| Full-day grid schedule for the venue owner | A list of "Confirmed" bookings by time is enough for 50 bookings per day | When requested |
| "Collected payment at court" checkbox | Belongs to UC-12 | UC-12 brief |
| API to filter bookings by date for the venue owner | The web app filters out past bookings. Enough for the pilot | When the list is slower than the 300 ms target |

## Acceptance criteria

Shared data: each test recreates this data before running, as in `apps/api/src/modules/bookings/bookings.e2e.test.ts`. Admin (`0900000000`). Venue owner "Bình" (`0912345678`) manages "Cầu lông A": opens 06:00, closes 23:00, has "Sân 1" and "Sân 2", 80,000 VND off-peak and 120,000 VND peak.

Venue owner "Dũng" (`0912345679`) manages "Cầu lông B" with "Sân 1". User "An" (`0901234567`). Current time is 20/11/2026 10:00 `Asia/Ho_Chi_Minh`. All times below are on 20/11/2026.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Bình is logged in | Bình calls `POST /api/owner/bookings` with "Sân 1", 17:00–18:00, `customerName` "Chú Tư", `customerPhone` `0987654321` | 201. `status` = `CONFIRMED`, `source` = `PHONE`, `priceTotal` = 120000, `confirmedAt` = 20/11/2026 10:00, `confirmDeadline` = null, `cancelledAt` = null, `customer` = `{ name: "Chú Tư", phone: "0987654321" }`. `createdById` in DB is Bình (BR-10) |
| AC-2 | Bình is logged in | Bình enters "Sân 1", 18:00–19:00, without name and phone number. Then Bình enters 19:00–20:00 with `customerName` "   " and `customerPhone` "" | Both return 201. `customer` = `{ name: "", phone: null }`. DB stores `customerName` = null and `customerPhone` = null |
| AC-3 | An has a "Pending" booking 20:00–21:00 on "Sân 1" | Bình enters "Sân 1", 20:30–21:30. Then Bình enters "Sân 1", 21:00–22:00 | The first returns 409 "This time slot was just booked" (BR-1, 5.0.E1). The second returns 201 |
| AC-4 | Bình is logged in | 20 requests from Bình entering "Sân 1", 17:00–18:00, sent concurrently | Exactly 1 request returns 201. 19 requests return 409 "This time slot was just booked". DB has exactly 1 booking for 17:00–18:00 |
| AC-5 | An submitted a request for "Sân 1", 17:00–18:00 at 14:00, so the confirmation deadline is 16:00 (BR-7) | Current time is 16:30. Bình enters "Sân 1", 17:00–18:00 | 201. An's booking changes to "Expired" (BR-8). The new booking is "Confirmed" |
| AC-6 | Bình is logged in | Bình sends 9 requests. Requests 1 to 6 have times: 17:15–18:15, 17:00–17:30, 05:00–06:00, 22:30–23:30, 09:30–10:30, 10:00–11:00. Request 7 has `customerPhone` `12345`. Request 8 has `customerName` of 101 characters. Request 9 has an extra `status` key | Each request returns 400. Error messages: (1) "Time must be in 30-minute steps". (2) "Each booking must be at least 1 hour long". (3), (4) "Outside opening hours". (5), (6) "Start time has already passed". (7) "Phone number must have 10 digits and start with 0". (8), (9) "Invalid booking data". No new booking is created |
| AC-7 | Bình is logged in | Bình enters "Sân 1" of "Cầu lông B". Then Bình enters a nonexistent `courtId` | Both return 404 "Court not found" (BR-23). No new booking is created |
| AC-8 | Bình has entered a booking for 17:00–18:00 as in AC-1. An and admin are logged in. Another request has no cookie | Each calls `POST /api/owner/bookings`, and `POST /api/owner/bookings/:id/cancel` with Bình's booking | An 403, admin 403 (BR-22), no cookie 401. No new booking is created. Bình's booking remains "Confirmed" |
| AC-9 | Bình has entered a booking for 17:00–18:00 (AC-1) | Bình calls `POST /api/owner/bookings/<id>/cancel` | 200. `status` = `CANCELLED`, `cancelledAt` = 20/11/2026 10:00. Then Bình re-enters 17:00–18:00 and returns 201 |
| AC-10 | Bình has entered a booking for 17:00–18:00. An has a "Pending" booking 20:00–21:00 on "Sân 1". Dũng enters a booking for 17:00–18:00 on Dũng's court | Bình cancels An's booking. Bình cancels Dũng's booking. Bình cancels a nonexistent UUID. Bình cancels `abc` | An's booking returns 409 "You can only cancel bookings you entered for phone customers". Dũng's booking and the nonexistent UUID return 404 "Booking not found". `abc` returns 400 "Invalid data". No booking changes |
| AC-11 | Bình has entered a booking for 11:00–12:00. Bình has cancelled the 17:00–18:00 booking as in AC-9 | Current time is 11:00. Bình cancels the 11:00–12:00 booking. Then Bình cancels the 17:00–18:00 booking a second time | Both return 409 "This booking can no longer be cancelled". The 11:00–12:00 booking remains "Confirmed" |
| AC-12 | Bình has entered a booking for 17:00–18:00 for "Chú Tư" | Bình calls `GET /api/owner/bookings?status=CONFIRMED` | The list includes that booking with `source` = `PHONE` and `customer` = `{ name: "Chú Tư", phone: "0987654321" }` |
| AC-13 | Bình is logged in | An sends 10 `POST /api/bookings` and Bình sends 10 `POST /api/owner/bookings`, all for "Sân 1", 20:00–21:00, all concurrently | Exactly 1 request returns 201. 19 requests return 409 "This time slot was just booked". No request returns 500. DB has exactly 1 booking for 20:00–21:00 |
| AC-14 | Bình is logged in | Bình enters "Sân 1", 10:30–11:30 | 201. The venue owner can enter a booking within 1 hour before play time. This is the intake flow: users who cannot book in the app call the venue owner |
| AC-15 | Bình is logged in on the web app, the "Enter phone booking" section has loaded "Cầu lông A" | Bình selects "Sân 1", date 20/11/2026, start time 17:00, duration 1 hour, enters name "Chú Tư" and phone `0987654321`, clicks "Save booking" | The form shows the preview price "120,000 VND" before saving. The web app calls `POST /api/owner/bookings` with `courtId` of "Sân 1", `startAt` `2026-11-20T17:00:00+07:00`, `endAt` `2026-11-20T18:00:00+07:00`, `customerName` "Chú Tư", `customerPhone` `0987654321`. The "Confirmed bookings" list shows the new booking with "Chú Tư" |
| AC-16 | As in AC-15 | Bình leaves the name and phone fields empty, then clicks "Save booking" | The body does not contain the keys `customerName` and `customerPhone`. The list shows the new booking with "Phone customer" and no `tel:` link |
| AC-17 | As in AC-15. API returns 409 "This time slot was just booked" | Bình clicks "Save booking" | The form displays that error message with `role="alert"`. The fields keep the entered values |
| AC-18 | The "Confirmed bookings" list receives from the API one `PHONE` booking and one `APP` booking that have not started yet, and one `PHONE` booking that ended at 09:00 | Bình clicks "Cancel" on the upcoming `PHONE` booking, then clicks "Confirm cancel" | The ended booking is not shown. Only the upcoming `PHONE` booking has a "Cancel" button. The web app calls `POST /api/owner/bookings/<id>/cancel`. That booking stays in the list with a "Cancelled" label until the page reloads |

## Contract

Zod in `packages/shared/src/booking.ts` is the single source of truth.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `CreatePhoneBookingRequest` | new | `{ courtId, startAt, endAt, customerName?, customerPhone? }`. `customerName`: string, trimmed, max 100 characters. Empty string after trimming means no name. `customerPhone`: `Phone`. Empty string means no number. Strict | — |
| `BookingView` | changed | — | Add `cancelledAt`: timestamp or null. `toView` populates this field |
| `POST /api/owner/bookings` | new | `CreatePhoneBookingRequest` | 201 `OwnerBookingView`. 400 "Invalid booking data" when Zod fails, except invalid phone number: message from `Phone`. 400 time: messages from AC-6. 401, 403 (not `OWNER`). 404 "Court not found" when court does not exist or belongs to another venue. 409 "This time slot was just booked" |
| `POST /api/owner/bookings/:id/cancel` | new | — | 200 `BookingView` with `status` = `CANCELLED`. 400 "Invalid data" when `:id` is not a UUID: `Id` pipe with `Messages.invalid`, as in `apps/api/src/modules/venues/venues.controller.ts`. 404 "Booking not found" when booking does not exist or belongs to another venue. 409 "You can only cancel bookings you entered for phone customers" when `source` = `APP`, until F-009. 409 "This booking can no longer be cancelled" when booking is no longer "Confirmed", or start time has arrived |
| `GET /api/owner/bookings?status=CONFIRMED` | unchanged | — | Already returns `PHONE` bookings with `customer` since F-002 |

Order in `POST /api/owner/bookings`:

1. Validate Zod. Check 30-minute grid (BR-2) and duration (BR-3), as in `BookingsService.request`.
2. Read court and venue. Not found, or `Venue.ownerId` differs from caller: 404.
3. Check opening hours. Check `startAt` > now, otherwise "Start time has already passed".
4. Inside a transaction, do the following in order:
   - Lock the court's `Venue` row (`FOR SHARE`). Re-check venue owner. If venue owner changed, return 404 "Court not found", as in `OwnerCourtsController.update`.
   - Lock the `Court` row (`FOR UPDATE`).
   - Re-read court and venue. Re-check opening hours.
   - Transition expired requests for the court to "Expired" (BR-8).
   - Calculate `priceTotal` per BR-5 using prices read after the lock.
   - Create booking: `status` = `CONFIRMED`, `source` = `PHONE`, `createdById` = caller, `confirmedAt` = now, `confirmDeadline` = null, `createdAt` = now per `Clock`.
5. Postgres EXCLUDE is the final guard for BR-1: map error `23P01` to 409.

`POST /api/owner/bookings/:id/cancel` runs inside a transaction:

1. Read `courtId` of the booking and `venueId` of the court. Not found: 404.
2. Lock the `Venue` row (`FOR SHARE`).
3. One conditional `updateMany`: `id`, `source` = `PHONE`, `status` = `CONFIRMED`, `startAt` > now, and court belongs to the caller's venue. The statement sets `status` = `CANCELLED` and `cancelledAt` = now.
4. When the statement updates no rows, the route reads the booking to choose the error code. Order: 404 for another venue, 409 `APP` source, 409 cannot cancel.

Lock order of all routes after this slice:

| Route | Lock |
|---|---|
| Venue owner enters booking | `Venue` (`FOR SHARE`), then `Court` (`FOR UPDATE`) |
| Venue owner cancels booking | `Venue` (`FOR SHARE`), then `Booking` row (`UPDATE`) |
| User submits request | `Court` (`FOR UPDATE`). Read `Venue` without lock |
| Venue owner edits prices (F-005) | `Venue` (`FOR SHARE`), then `Court` (`UPDATE`) |
| Venue owner edits hours (F-005) | `Venue` (`FOR UPDATE`) |
| Admin edits venue | `Venue` (`FOR UPDATE`), then `User` (`FOR SHARE`) when changing venue owner |
| Admin edits court | `Court` (`UPDATE`) |
| Venue owner confirms or rejects | `Booking` row (`UPDATE`) |

No route locks `Court` or `Booking` before locking `Venue`, so there is no wait cycle. AC-13 runs both entry paths concurrently on real Postgres.

## Data

| Table | Change | Migration step |
|---|---|---|
| — | No schema change. `Booking.source`, `customerName`, `customerPhone`, `confirmedAt`, `cancelledAt` already exist from F-002 | — |

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract and API: `CreatePhoneBookingRequest`, `BookingView.cancelledAt`, two venue owner routes, `PROGRESS.md`, this brief with Status: accepted | `packages/shared/src/booking.ts`, `packages/shared/src/booking.test.ts`, `apps/api/src/modules/bookings/` (including new test file `phone-bookings.e2e.test.ts`), `PROGRESS.md`, this brief file | Zod tests for AC-2 and AC-6. AC-1 to AC-14 in `phone-bookings.e2e.test.ts`. Existing tests in `bookings.e2e.test.ts` still pass |
| 2 | Screen: "Enter phone booking" form and "Confirmed bookings" list with "Cancel" button for `PHONE` bookings. `OwnerRequests` hides `tel:` link when there is no number. `PROGRESS.md` | `apps/web/src/features/bookings/`, `apps/web/src/app/App.tsx` (only add two sections to the venue owner screen), `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-15 to AC-18 |

Web form:

- The court select lists courts from all of the venue owner's venues, formatted as "Cầu lông A · Sân 1", from `GET /api/owner/venues` via `lib/api.ts`. The form does not import from `features/venues`.
- The date field is `input type="date"`, defaulting to today in `Asia/Ho_Chi_Minh`.
- The start time field lists 30-minute slots within the venue's opening hours, excluding slots where 1 hour later exceeds the closing time. When the date is today, the field only lists slots after now.
- The duration field: 1 hour, 1 hour 30, 2 hours, 2 hours 30, 3 hours. Only show durations that do not exceed the closing time.
- The name and phone number fields are optional. When a field is left empty, the body omits that key.
- The preview price uses `bookingPrice` from `packages/shared` with the loaded court's prices.
- The "Confirmed bookings" list fetches `GET /api/owner/bookings?status=CONFIRMED`, shows only bookings with `endAt` after now, sorted by start time. A booking without a name shows "Phone customer". Without a number, there is no `tel:` link.
- The "Cancel" button asks again with a "Confirm cancel" button before calling the API.
- The screen remains usable at 390px width.

## Edit boundaries

- May edit: the paths in the Build order table, `pnpm-lock.yaml` when needed.
- Leave unchanged without approval: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, `apps/api/prisma/`, `apps/api/src/modules/auth/`, `apps/api/src/modules/admin/`, `apps/api/src/modules/venues/`, `apps/api/src/modules/database/`, `apps/web/src/features/venues/`, `apps/web/src/features/admin/`, `apps/web/src/components/`, files in `docs/en/requirements/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: venue owner enters and user submits request for the same time | `POST /api/owner/bookings`, `POST /api/bookings` | Both lock the `Court` row. EXCLUDE is the final guard. AC-13 runs both paths concurrently. AC-4 runs 20 concurrent entries. Review in a fresh session |
| Concurrency: admin transfers venue while old venue owner enters or cancels | Both venue owner routes | `Venue` (`FOR SHARE`) before any other lock, as in F-005 edit prices. Review in a fresh session |
| Money: price of phone booking | `priceTotal` | BR-5 with prices read after lock, as in F-005. AC-1. Review in a fresh session |
| Personal data: customer name and phone number | `Booking.customerName`, `customerPhone` | Visible only to the venue's owner, via `GET /api/owner/bookings` (BR-20). Optional. Omitted from `GET /api/venues`. `BookingView` omits these two fields. Review in a fresh session |
| Authorization: venue owner enters or cancels on someone else's court (BR-23) | Both routes | Check `ownerId` after locking `Venue`, and in the `updateMany` condition. AC-7, AC-10 |
| Venue owner cancels a user's booking before F-009 | Cancel route | Condition `source` = `PHONE`. AC-10 |

## Assumptions

- The venue owner cannot enter a booking whose start time has passed. The schedule in the app is used to block overlapping slots, and past times can no longer be booked by anyone. The intake does not mention entering bookings after play time.
- The venue owner can cancel a "Confirmed" `PHONE` booking up to the exact start time. The 6-hour rule of BR-11 applies only to users booking in the app. The venue owner is the one receiving the cancellation call.
- The cancel route returns 409 for `APP` bookings until F-009. F-009 adds venue owner cancellation of `APP` bookings when a user calls for a late cancellation.
- When the venue owner enters a booking, expired requests on that court transition to "Expired" first, just like user requests (BR-8).
- `PHONE` bookings have no confirmation deadline, so `confirmDeadline` = null.
- The cancel route returns 404 for bookings belonging to another venue, so as not to leak which id exists, as in F-005. The `decide` route of F-002 returns 403, and stays as is. Do not change the cancel route to match `decide`.
- `customer.name` is an empty string when there is no name, as in `OwnerBookingView` of F-002. The web app displays "Phone customer".
- `GET /api/bookings/mine` for the venue owner also returns `PHONE` bookings that the venue owner entered, because `createdById` is the venue owner. The venue owner screen does not display that list. F-009 decides whether to keep this behavior.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Does the venue owner need to enter bookings after play time, so UC-12 metrics are complete? | You, when doing UC-12 | no |
| How long to keep phone customer names and phone numbers, and how to delete them on customer request (Law 91/2025)? Customers have no account, so BR-26 does not apply | You, with legal counsel | no |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
