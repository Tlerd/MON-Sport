---
style: ste80
lang: en
---

# F-008: View court free slots

Status: draft
Source: intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`: UC-2 (section "UC-2: select court", UC-2 example), Launch order. `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-2 (2.0 step 5, 2.0.E1, Assumptions: unauthenticated users can view free slots). `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-1, BR-2, BR-3, BR-8, BR-20, BR-27. F-002 already built the short booking form (select venue, court, time).

## Goal

Users, including unauthenticated users, select a court and a date, then see the free time ranges with a "Call venue owner" button. Verify with the intake example: a 19:00–20:00 booking already exists, so that hour does not show as free. The 20:00–21:00 hour shows as free.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Search by court name (UC-2 2.1) | It is web work, no new API needed. Split out to keep each brief under 3 pull requests | Brief F-010 |
| Click a free range to pre-fill the booking form | Merging two forms is separate design work. This slice only adds the view | When the booking form is reworked |
| Limit the number of days to book in advance | The intake does not state this rule. Do not invent rules | When venue owners request it |
| Show the name of the person who booked | Personal data (BR-20). Only the venue owner sees it | No plan |
| Update immediately when someone books | Belongs to UC-14. Users reload to see new hours | Brief for UC-14 |
| Rate limit requests from one IP | BR-30 only applies to login and registration. 200 views per day does not need it yet | When logs show abuse |

## Assumptions

| Assumption | Reason |
|---|---|
| Each free range has one "Call venue owner" button, not one button per hour | The intake says "Each free hour has a Call venue owner button". A 20:00–23:00 range has three free hours, and all three share the same phone number. One button per range keeps the screen clean. The intake's UC-2 example still holds: 20:00–21:00 is inside a range with a button. The user can change this later if wanted |
| No limit on the number of days to view in advance | The intake has no such rule |
| `USER` selects the venue and court twice: once in the free slots section, once in the "Book court" form | Merging the two forms is outside this slice (see Non-goals) |

## Acceptance criteria

Shared data: each test recreates this data before running, like `apps/api/src/modules/bookings/phone-bookings.e2e.test.ts`. Venue owner "Bình" (`0912345678`) manages "Cầu lông A": opens 06:00, closes 23:00, has "Court 1" and "Court 2". Venue owner "Dũng" manages "Cầu lông B" with "Court 1": opens 08:00, closes 24:00. User "An". Now is 20/11/2026 10:00 `Asia/Ho_Chi_Minh`.

Times in the "Then" column are `Asia/Ho_Chi_Minh` time. The response returns `startAt` and `endAt` in UTC, for example 06:00 on 21/11 is `2026-11-20T23:00:00.000Z`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Court 1 has no booking. No cookie | Call `GET /api/courts/<Court 1>/availability?date=2026-11-21` | 200. Body has exact keys `courtId`, `date`, `opensAt`, `closesAt`, `free`. `opensAt` = 360, `closesAt` = 1380. `free` = one range 06:00–23:00 on 21/11: `startAt` `2026-11-20T23:00:00.000Z`, `endAt` `2026-11-21T16:00:00.000Z` |
| AC-2 | Court 1 has a "Confirmed" booking 19:00–20:00 on 20/11 | Call availability for date 2026-11-20 | `free` = 10:30–19:00 and 20:00–23:00. The earliest start time is the first 30-minute mark after now, because a booking must start after now |
| AC-3 | Court 1 has a "Pending" booking 20:00–21:00 on 20/11, confirmation deadline 12:00 | Call availability at 10:00, at 12:00 exact, and at 12:01 | At 10:00 `free` = 10:30–20:00 and 21:00–23:00 (BR-1). At 12:00 exact the booking still holds the slot, because the deadline only passes when `now` > deadline (BR-8): `free` = 12:30–20:00 and 21:00–23:00. At 12:01 `free` = 12:30–23:00, so 20:00–21:00 is free again. The booking in DB remains "Pending": the API writes nothing |
| AC-4 | Court 1 has three bookings 20:00–21:00 on 20/11 in status "Rejected", "Expired", "Cancelled" | Call availability for date 2026-11-20 | `free` = 10:30–23:00. These three statuses do not hold the slot |
| AC-5 | Court 1 has "Confirmed" bookings 19:00–20:00 and 20:00–21:00 on 20/11 | Call availability for date 2026-11-20 | `free` = 10:30–19:00 and 21:00–23:00. Two adjacent slots leave no gap between them (BR-1) |
| AC-6 | Court 1 has "Confirmed" bookings 06:00–09:30 and 10:00–23:00 on 21/11 | Call availability for date 2026-11-21 | `free` = empty. The 09:30–10:00 range is 30 minutes long, shorter than 1 hour, so it is dropped (BR-3) |
| AC-7 | Now is 20/11/2026 10:00 | Call availability for date 2026-11-19. Then set time to 23:10 on 20/11 and call for date 2026-11-20 | Both receive 200 with empty `free`. The earliest start mark is after the closing time of that day |
| AC-8 | Court 2 "Cầu lông A" has a "Confirmed" booking 19:00–20:00 on 21/11 | Call availability of Court 1 "Cầu lông A" and of Court 1 "Cầu lông B" for date 2026-11-21 | Court 1 "Cầu lông A": one range 06:00–23:00. Court 1 "Cầu lông B": one range 08:00–24:00, `opensAt` = 480, `closesAt` = 1440, `endAt` `2026-11-21T17:00:00.000Z` |
| AC-9 | No special condition | Call availability with `courtId` not in DB. Then call with `:id` = `abc`. Then with date `2026-13-45`, `21-11-2026`, missing `date`, and extra key `x=1` | Court missing: 404 "Court not found". `abc` and any invalid query: 400 "Invalid data" |
| AC-10 | Court 1 has a "Confirmed" booking entered for customer "Chú Tư" `0987654321` | Call availability without cookie | Body has no `customer`, `createdById`, `status`, `priceTotal`, or customer phone number. The server reads from DB only `startAt` and `endAt` of the booking |
| AC-11 | Unauthenticated user opens the app. `GET /api/venues` returns "Cầu lông A" (`0912345678`) with "Court 1" and "Court 2". The availability API for 20/11/2026 returns two ranges: 10:30–19:00 and 20:00–23:00 | User selects "Cầu lông A", "Court 1", date 20/11/2026 | The free slots section shows the notice "The app just launched. Please call the venue owner and check the details carefully before booking." Web calls `GET /api/courts/<Court 1>/availability?date=2026-11-20`. The list has two items "10:30–19:00" and "20:00–23:00", and no item contains 19:00–20:00. Each item has a link "Call venue owner 0912345678" with `href` `tel:0912345678` |
| AC-12 | Same as AC-11. API returns empty `free` | User selects a court and a date | The page shows "No free slots on this day. Please choose another date." in a `role="status"` region. No "Call venue owner" link for time ranges |
| AC-13 | Same as AC-11. First selection returns the two ranges of AC-11 | User switches to another date, and API returns 500 | The page shows "Could not load free slots" with `role="alert"`. The old slot list is cleared |
| AC-14 | App has a logged-in `USER` role user, then an unauthenticated user, then a venue owner, then an admin | Open the app in each state | Unauthenticated users and `USER` see the free slots section. The notice "The app just launched..." appears exactly once per role: the free slots section only shows it to unauthenticated users, because the "Book court" form of `USER` already has that notice. `USER` still sees the "Book court" form as before. Venue owners and admins do not see this section |
| AC-15 | Same as AC-11. API of "Cầu lông B" returns one range 08:00–24:00 (`endAt` `2026-11-21T17:00:00.000Z`) | User selects "Cầu lông B", "Court 1", date 21/11/2026 | The list has one item "08:00–24:00" |

## Contract

Zod in `packages/shared/src/availability.ts` is the single source. The pure function `freeRanges` also lives here, so the server and tests share it.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `AvailabilityQuery` | new | `{ date }`. `date`: valid `YYYY-MM-DD` string. Strict | — |
| `FreeRange` | new | — | `{ startAt, endAt }`, each field is an ISO UTC timestamp |
| `Availability` | new | — | `{ courtId, date, opensAt, closesAt, free: FreeRange[] }` |
| `freeRanges(input)` | new | `{ date, opensAt, closesAt, now, busy: { startAt, endAt }[] }` | `FreeRange[]` sorted by time |
| `GET /api/courts/:id/availability?date=` | new, public (no cookie needed) | `AvailabilityQuery` | 200 `Availability`. 400 "Invalid data" when `:id` is not a UUID or query is invalid. 404 "Court not found" |

Rules of `freeRanges`, in order:

1. `windowStart` is `opensAt` of `date`, `windowEnd` is `closesAt` of `date`, `Asia/Ho_Chi_Minh` time (BR-27). `closesAt` = 1440 is 00:00 the next day.
2. `earliest` is the first 30-minute mark greater than `now` (BR-2). The start point is the greater value of `windowStart` and `earliest`. When the start point ≥ `windowEnd`, the result is empty.
3. Subtract the `busy` ranges from the window from the start point to `windowEnd`. Two adjacent slots leave no gap.
4. Drop ranges shorter than 1 hour (BR-3).

The screen counts minutes from 00:00 of `date`, so closing time 1440 displays as "24:00" using `hhmm`. The screen discards responses from an older selection when `courtId` or `date` no longer matches the current selection.

The server only reads. The query gets `select: { startAt: true, endAt: true }` of bookings with this `courtId`, `status` = `CONFIRMED` or (`status` = `PENDING` and `confirmDeadline` ≥ now), `startAt` < `windowEnd` and `endAt` > `windowStart`. The server does not call `expire` and does not lock any row (BR-8). Reading needs no lock, because booking still blocks overlaps with EXCLUDE (BR-1).

## Data

No schema change. No migration. The query uses the existing `Booking(courtId, status)` index.

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract: Zod, `freeRanges` | `packages/shared/src/availability.ts`, `packages/shared/src/availability.test.ts`, `packages/shared/src/index.ts` | Test `freeRanges` with values from AC-2 to AC-8, and `AvailabilityQuery` |
| 2 | Server: public route | `apps/api/src/modules/venues/availability.controller.ts`, `apps/api/src/modules/venues/availability.e2e.test.ts`, `apps/api/src/modules/venues/venues.module.ts` | AC-1 to AC-10 |
| 3 | Screen: free slots | `apps/web/src/features/venues/VenueBrowser.tsx`, `apps/web/src/features/venues/VenueBrowser.test.tsx`, `apps/web/src/app/App.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-11 to AC-15 |

## Edit boundaries

- May edit: the paths in "Build order", and `PROGRESS.md` in the last pull request.
- Leave unchanged without approval: `apps/api/prisma/`, `apps/api/src/modules/bookings/`, `apps/web/src/features/bookings/`, `packages/shared/src/booking.ts`, `packages/shared/src/booking-time.ts`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Public route reads the `Booking` table, which has customer personal data (BR-20) | Step 2 | Query only `select` `startAt` and `endAt`. AC-10 checks body. Review in a fresh session, and `rule-review` because the pull request touches personal data |
| Wrong free slots make users call the venue owner in vain | `freeRanges` | AC-2 to AC-8. Test pure function with many boundary values, including `now` equal to deadline and `closesAt` = 1440 |
| Timezone offset at day boundaries | `freeRanges` | AC-1 and AC-8 compare UTC `startAt` with `Asia/Ho_Chi_Minh` time |
| Route reads during concurrent booking | Step 2 | Route only reads. Booking is still blocked by EXCLUDE (BR-1). Free slots are only a suggestion, not a promise |

Step 1 and step 3 need a Reviewer in a fresh session. Step 2 needs a Reviewer and `rule-review`.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| "Call venue owner" button per range or per hour? See "Assumptions" | User | No |
| Is a limit on the number of days to view in advance needed? | User | No |

## Done when

- Every AC has a passing test with its label in the name.
- `pnpm check` passes on the last pull request.
- A Reviewer in a fresh session reviewed each pull request.
