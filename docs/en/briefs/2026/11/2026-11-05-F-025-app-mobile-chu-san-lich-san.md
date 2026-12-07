---
style: ste80
lang: en
---

# F-025: Owner court schedule tab and phone booking entry on the mobile app

Status: accepted
Source: `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md` (step 6, table "Main screens", row "Court schedule (owner)"), UC-5, BR-1, BR-2, BR-3, BR-4, BR-23, BR-27. `docs/en/briefs/F-007` (API for phone booking entry). `docs/en/briefs/F-008` (available slots API). `DESIGN.md` ("Courts by hours"). Decisions follow "Autonomy" in `AGENTS.md`: see "Assumptions".

## Goal

An owner opens the "Court schedule" tab on `/app/chu-san/lich`, selects a date, sees the available slots for each court and the bookings for the day, and taps an available slot to enter a booking for a phone customer. Verify with `verify-flow --app mobile` at 360px and 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Change API or schema | `GET /api/owner/venues`, `GET /api/courts/:id/availability`, `GET /api/owner/bookings`, and `POST /api/owner/bookings` are sufficient (F-005, F-007, F-008) | Not needed |
| Cancel a booking from Court schedule | Separate slice, to keep the brief within 3 PRs. Web can still cancel | Later brief |
| Edit prices and opening hours | Belongs to the "Venues and pricing" screen on web (F-005) | Not planned on app |
| "Revenue" tab | Separate slice | Later brief |
| Drag to select multiple slots | The sheet has duration chips | Not planned |
| Change `apps/web` | Web works correctly | Not needed |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

All times in the table are in `Asia/Ho_Chi_Minh`. Tests write times with an offset, for example `2026-11-06T18:00:00+07:00`, because CI runs in UTC (BR-27). The fake clock for the tests is `2026-11-06T15:10:00+07:00`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | An owner (`OWNER`) has a venue "Badminton A" open 06:00-22:00 with "Court 1" and "Court 2". Each court has `priceNormal` 100,000 VND and `pricePeak` 150,000 VND. `GET /api/courts/:id/availability?date=2026-11-06` returns available slots 15:30-22:00 for "Court 1" and 15:30-18:00, 20:00-22:00 for "Court 2" | Open `/app/chu-san/lich` | Shows date chips (7 days, the first chip is "Today" like the Book court tab, and this chip is selected) and a row of 30-minute slots for each court (`SlotRow`). Startable slots (slots with at least 1 hour available from that slot) are buttons. Slots 18:00-19:30 of "Court 2" are not tappable. The app sends exactly one `GET .../availability` per court |
| AC-2 | Owner has 2 venues | Open the tab | Shows venue chips by name. The first venue (by name) is selected. Tapping another venue chip switches the rows to the courts of that venue. Owner with 1 venue: no venue chips |
| AC-3 | Same as AC-1. `GET /api/owner/bookings?status=CONFIRMED` and `?status=PENDING` return bookings across multiple dates and multiple venues | Open the tab | Below the grid, the "Bookings of the day" section shows only bookings for the selected date and venue, sorted by `startAt`. Each row shows the court, time "18:00–19:30", customer name, customer phone as a `tel:` link when present, and label "Confirmed" or "Pending". No bookings: "No bookings for this day" |
| AC-4 | Same as AC-1 | Tap the 16:00 slot of "Court 1" | The "Enter phone booking" sheet opens with "Court 1", "16:00 on 06/11/2026", and the price. The sheet has duration chips "1 hour", "1.5 hours", "2 hours", "2.5 hours", "3 hours", showing only durations that fit the available slots. The sheet has "Customer name" and "Phone number" fields, both optional. "1 hour" is preselected and the price is "100,000 VND". Selecting "2 hours" shows the price "250,000 VND" (BR-4: 16:00-17:00 normal price, 17:00-18:00 peak price). "Customer name" accepts up to 100 characters |
| AC-5 | Sheet from AC-4 with "2 hours", name "Uncle Ba", phone `0901234567` | Tap "Save booking" | The app sends one `POST /api/owner/bookings` with `courtId`, `startAt` `2026-11-06T16:00:00+07:00` in ISO format, `endAt` 18:00, `customerName`, `customerPhone`. The button locks while waiting. On success: the sheet closes, shows "Booking saved", and the app reloads available slots for "Court 1" and the booking list. Empty name and phone omit those fields |
| AC-6 | Sheet from AC-5. The API returns 5 results in turn: 409 "This time slot was just booked". 409 "Request is being processed, please try again". 400 with phone number text. 400 "Start time has passed". Network error | Tap "Save booking". Another time the API returns 404 "Court not found" | 409 already booked: sheet closes, shows API text, app reloads available slots. 404: sheet closes, shows API text, app reloads venue list. 409 `BUSY`, 400, and network error: sheet stays open, button unlocks, shows API text (network error: "Could not save booking. Try again.") inside the sheet. Entered data remains |
| AC-7 | Clock at 15:10 | Open today's tab | Slot 15:00 and earlier slots are not tappable. Slot 15:30 is tappable: the owner enters bookings starting after `now` (BR-2), without the 1-hour lead time required for players |
| AC-8 | Switch date chip from "Today" (06/11) to "Sat 07/11" before the 06/11 load finishes | The older load returns later | The app discards the stale result. The grid and list show only "Sat 07/11" |
| AC-9 | Guest not signed in, `USER` account, or expired session (401) | Open `/app/chu-san/lich`, or save a booking | Guest: sees "Sign in to view court schedule" and a "Sign in" button. `USER`: app navigates to `/app/`. Neither calls owner APIs. 401: sign-in sheet opens with "Session expired. Please sign in again.", and data in the booking entry sheet remains |
| AC-10 | One `GET /api/owner/venues` error. One `GET .../availability` error for a single court. Owner with no venues | Open the tab | Venues error: "Could not load" and a "Retry" button. Court error: that court's row shows "Could not load available slots" and other courts still appear. No venues: "You have no venues yet" |
| AC-11 | Grid and sheet at 360px and 390px. Very long customer name | Tab is open | The page does not scroll horizontally. Only the slot rows scroll horizontally. Every button and tappable slot is at least 44px tall. Long text wraps |
| AC-12 | `verify-flow` flow `mobile-owner-schedule`: seeded owner opens "Court schedule" at 360px and 390px | Flow runs | Flow selects tomorrow, taps the first available slot of `VERIFY_COURT`, enters name `test-verify`, saves, and sees the new row in "Bookings of the day". Flow verifies `CONFIRMED` via API and then cancels that exact booking using `POST /api/owner/bookings/:id/cancel`. The page does not scroll horizontally. The report records 0 failed steps. On live when `VERIFY_VENUE` or `VERIFY_COURT` is missing, the flow ends with SKIP (`requireTestCourt`). Each run leaves one `CANCELLED` phone booking, or `CONFIRMED` if the flow stops before the cancel step |
| AC-13 | `ownerStartableMinutes(date, free, now)` | Call with available slots 15:30-22:00 on 06/11/2026 and `now` 15:10, then with `now` 21:05. Then with date 07/11/2026, available slots 08:00-10:00 that day, and `now` 15:10 on 06/11 | Returns 930, 960, …, 1260 (15:30 to 21:00, every 30 minutes, with at least 1 hour available), then `[]` (21:30 does not have 1 hour, 21:00 has passed), then `[480, 510, 540]`. Minutes are minutes from 00:00 |
| AC-14 | `ownerDurationsAt(date, start, free, now)` | Call with date 06/11/2026, available slots 15:30-18:00, `now` 15:10, `start` 16:00, then `start` 17:00, then `start` 15:00 | Returns `[60, 90, 120]`, then `[60]`, then `[]` |
| AC-15 | `bookingsOfDay(bookings, date, courtIds)` | Call with bookings from 2 days and 2 venues, date 06/11/2026, and the courts of one venue | Returns only bookings whose `startAt` is on 06/11/2026 (Vietnam time) and whose `courtId` is in the list, sorted by `startAt` ascending |

## Contract

No changes to `packages/shared` and no changes to the API.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `GET /api/owner/venues` | unchanged | none | 200 `VenueView[]` with `courts`, `opensAt`, `closesAt`. Only the owner's venues (BR-23) |
| `GET /api/courts/:id/availability?date=YYYY-MM-DD` | unchanged | none | 200 `Availability` (`free`). Public |
| `GET /api/owner/bookings?status=CONFIRMED` and `?status=PENDING` | unchanged | none | 200 `OwnerBookingView[]` ordered by `startAt` |
| `POST /api/owner/bookings` | unchanged | `CreatePhoneBookingRequest`: `courtId`, `startAt`, `endAt`, `customerName?`, `customerPhone?` | 201 `OwnerBookingView` (`CONFIRMED`, `PHONE`). 400 "Times must be in 30-minute steps", "Each booking must be at least 1 hour long", "Start time has passed", phone number text (`PHONE_MESSAGE`), "Outside opening hours", "Invalid booking data" when body fails schema (for example `customerName` longer than 100 characters). 403. 404 "Court not found". 409 "This time slot was just booked" (BR-1). 409 `BUSY` |

The new part lives in `packages/client/src/owner-schedule.ts`: pure functions `ownerStartableMinutes`, `ownerDurationsAt`, and `bookingsOfDay`. The screen reuses `SlotRow`, `Sheet`, `slotAt`, `dayChipLabel`, `bookingPrice`, `formatSlot`, and `formatVnd`.

## Data

No changes. No new tables, no migrations.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Pure functions: `ownerStartableMinutes`, `ownerDurationsAt`, `bookingsOfDay` | `packages/client/src/owner-schedule.ts`, `packages/client/src/owner-schedule.test.ts`, `packages/client/src/index.ts` | AC-13, AC-14, AC-15 |
| 2 | Court schedule screen and booking entry sheet. Router replaces `EmptyTab` of `chu-san/lich` | `apps/mobile/src/features/owner/ScheduleScreen.tsx`, `apps/mobile/src/features/owner/ScheduleScreen.test.tsx`, `apps/mobile/src/features/owner/PhoneBookingSheet.tsx`, `apps/mobile/src/features/owner/PhoneBookingSheet.test.tsx`, `apps/mobile/src/features/owner/DayBookings.tsx`, `apps/mobile/src/app/router.tsx` | AC-1 to AC-11 |
| 3 | `verify-flow` flow and `PROGRESS.md` | `.agents/skills/verify-flow/references/flows/mobile-owner-schedule.md`, `.agents/skills/verify-flow/scripts/mobile-owner-schedule.mjs`, `.agents/skills/verify-flow/scripts/run.mjs`, `.agents/skills/verify-flow/SKILL.md`, `.agents/skills/verify-flow/references/targets.md`, `PROGRESS.md` | AC-12 |

## Edit boundaries

- May edit: the paths in the "Build order" table. `@map.md` is updated with `pnpm map`.
- Leave unchanged without approval: `apps/web/`, `apps/api/`, `packages/shared/`, `prisma/`, `apps/mobile/src/components/`, `apps/mobile/src/app/App.tsx`, `apps/mobile/src/features/owner/RequestsScreen.tsx`, and other features under `apps/mobile/src/features/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: a player sends a request or another owner enters the same slot | Step 2 | The server locks `Court` and the `EXCLUDE` constraint returns 409 (BR-1, F-007). The app shows the 409 text and reloads available slots (AC-6). The app never adds a booking locally before receiving 201 |
| Money: price in the sheet differs from the price saved by the server | Sheet in step 2 | The sheet only displays `bookingPrice` from `packages/shared`, the same function the server uses. The server computes `priceTotal` itself |
| Personal data: customer name and phone | Step 2 | The app sends the phone number only when the owner enters it. The API returns only bookings for the owner's courts (BR-23). The phone number is shown only as a `tel:` link. The app does not store it in `localStorage` |
| Double tap creates two bookings | Step 2 | The button locks while waiting. The server rejects duplicate bookings (BR-1) |
| Live flow leaves a `CONFIRMED` booking | Step 3 | The flow cancels the exact booking it creates. `VERIFY_VENUE` and `VERIFY_COURT` select the test court on live |

No server code or schema changes. The booking entry flow already had `rule-review` in F-007. No new `rule-review` is needed.

## Assumptions

1. The owner enters bookings starting after `now`, without the 1-hour lead time (BR-2 and F-007). Reason: the server allows it, and phone customers often want to play right away.
2. Duration chips run from 1 hour to 3 hours, like web (`DURATIONS`).
3. The "Bookings of the day" list fetches from `GET /api/owner/bookings` for both statuses and filters on the app side. Reason: no API changes. The number of bookings for one owner is still small.
4. Date chips cover 7 days starting today, like the Book court tab (F-020).
5. Cancelling a booking from the app is outside this brief. Owners cancel on web.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Does the grid need to show the customer name directly on booked slots? `SlotRow` currently only has available slots and blocked slots | Project owner | No |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The flow `mobile-owner-schedule` runs in the check `image`.
