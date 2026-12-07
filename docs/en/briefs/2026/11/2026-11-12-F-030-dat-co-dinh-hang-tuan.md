---
style: ste80
lang: en
---

# F-030: Weekly recurring booking

Status: draft
Source: `docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md` (section W2, UC-16). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. User on 12/11/2026: code all V2 features, use the swarm of agy 3.8, do not ask again.

## Goal

A venue owner enters a phone booking once, repeating at the same time each week for 2 to 12 weeks. The system creates one booking per week under the same `Court` lock (BR-6). Verify with API tests and "Court Schedule" web screen tests.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Cancel the entire series with one command | The venue owner cancels each session using the existing cancel command (F-009). Adding a new command requires new rules | When you need it |
| Recurring booking for app users | Intake W2 only specifies venue owners | Later brief |
| Change the time or number of weeks of a created series | Requires a series edit screen | When you need it |
| Mobile app | Build web first (`ke-hoach-v2.md`) | W2 app brief |
| New `verify-flow` flow | Existing venue owner flows must pass. A new flow needs a separate test account | When porting to the app |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

- AC-1: `RecurringPhoneBookingRequest` accepts the fields of `CreatePhoneBookingRequest` and `weeks` as an integer from 2 to 12. Values 1, 13, and 2.5 are rejected. `RecurringPhoneBookingResponse` has `seriesId`, `created` (array of `OwnerBookingView`), and `skipped` (array of `{ startAt, endAt }`).
- AC-2: `POST /api/owner/bookings/recurring` with `weeks` = 4 on an available court creates 4 `CONFIRMED` bookings, source `PHONE`, spaced exactly 7 days apart, with the same `seriesId`. `priceTotal` of each session equals `bookingPrice` at the court price at booking time (BR-5, BR-6). The response has 4 sessions in `created` and an empty `skipped`.
- AC-3: Week 2 overlaps with an existing `CONFIRMED` booking. The response has 3 sessions in `created`, and `skipped` has the exact time of week 2. The existing booking is unchanged (BR-1, BR-54).
- AC-4: Every week overlaps. The API returns 409 "All sessions are already booked", and creates no bookings.
- AC-5: A `PENDING` request that has passed its confirmation deadline does not block a session that overlaps with it. That request becomes `EXPIRED` before creating the series (BR-8).
- AC-6: Two recurring booking commands for the same court and same time are sent at the same time. Each time slot has only one active booking (BR-1). One command receives 201 with 4 sessions. The other command receives 409 "All sessions are already booked".
- AC-7: A venue owner who does not own the court receives the same error as the phone booking command (F-007). A past start time receives 400 "Start time is in the past". A time outside opening hours receives the same 400 error as F-007.
- AC-8: The migration only adds the `Booking.seriesId` column (nullable). Existing bookings keep `seriesId` as `null`. `OwnerBookingView` has `seriesId` (`null` when not part of a series).
- AC-9: On "Court Schedule" on the web, the phone booking form has a "Repeat weekly" checkbox. When unchecked, the form sends the exact old request to `/api/owner/bookings`. When checked, the form shows a "Weeks" field with values 2 to 12, default 4, and sends `POST /api/owner/bookings/recurring` with `weeks`.
- AC-10: After a successful recurring booking, the screen shows "Created 3 sessions". When `skipped` is not empty, the screen also shows "Skipped 1 overlapping session: 20/11" (dates in Vietnam time, format dd/mm, separated by commas). The schedule reloads. When the API returns 409, the screen shows the API message.

## Contract

`packages/shared/src/booking.ts`:

```ts
export const RECURRING_MIN_WEEKS = 2;
export const RECURRING_MAX_WEEKS = 12;
export const ALL_WEEKS_TAKEN = 'Mọi buổi đều đã có người đặt';

export const RecurringPhoneBookingRequest = CreatePhoneBookingRequest.extend({
  weeks: z.int().min(RECURRING_MIN_WEEKS).max(RECURRING_MAX_WEEKS),
}).strict();
export type RecurringPhoneBookingRequest = z.infer<typeof RecurringPhoneBookingRequest>;

export const RecurringPhoneBookingResponse = z.object({
  seriesId: z.uuid(),
  created: z.array(OwnerBookingView),
  skipped: z.array(z.object({ startAt: Instant, endAt: Instant })),
});
export type RecurringPhoneBookingResponse = z.infer<typeof RecurringPhoneBookingResponse>;

// BookingView: thêm seriesId: z.uuid().nullable().optional(). `optional` giữ app hiện có type-check được.
```

New route: `POST /api/owner/bookings/recurring`, role `OWNER`, returns 201 with `RecurringPhoneBookingResponse`. Invalid requests return 400 like `POST /api/owner/bookings` (phone number errors use `PHONE_MESSAGE`). Session k (k = 0 to `weeks` − 1) has `startAt + 7k days` and `endAt + 7k days`. Vietnam has no daylight saving time, so adding 7 × 24 hours is exact.

## Data

- New column `Booking.seriesId String? @db.Uuid`, indexed. No separate series table: a series is simply a group of bookings with the same `seriesId`.
- Migration `20261112000000_f030_booking_series`. Adds only the column and index.
- Record `Booking.seriesId` in `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`. Add BR-54 to `business-rules.md` and UC-16 to `use-cases.md`.

## Lock order

One transaction for the entire series: `Venue` (FOR SHARE, like F-007), then `Court` (FOR UPDATE), once. After locking: read the court price, expire overdue requests for the court (BR-8), read active bookings overlapping each session, skip overlapping sessions, and insert the remaining sessions. The `EXCLUDE` constraint remains the final guard: if it reports an overlap, the entire transaction rolls back and the API returns 409 `TAKEN`. Deadlock (40P01) retries once like `insertUnderLock`.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract, schema, server | `packages/shared/src/booking.ts`, `packages/shared/src/booking.test.ts`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/`, `apps/api/prisma/migration.test.ts`, `apps/api/src/modules/bookings/`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `docs/en/requirements/2026/10/2026-10-16-use-cases.md`, `HUMAN_DECISIONS.md`, `PROGRESS.md`, `@map.md` | AC-1 to AC-8 |
| 2 | Screen | `apps/web/src/app/SchedulePage.tsx`, `apps/web/src/app/SchedulePage.test.tsx`, `apps/web/src/styles.css`, `@map.md` | AC-9, AC-10 |

## Edit boundaries

- May edit: the paths in "Build order", in their respective steps.
- Leave unchanged without approval: `apps/mobile/`, `packages/client/`, `apps/api/src/modules/matches/`, `apps/api/src/modules/finance/`, existing migrations, `DESIGN.md`, `REVIEW.md`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: multiple sessions under one `Court` lock | Step 1 | One transaction, F-007 lock order. AC-6. Review with the strongest model and skill `rule-review` |
| Schema: adding column | Step 1 | Add only, nullable. AC-8 |
| Money: price per session | Step 1 | Price read after lock, for each session (BR-6). AC-2 |
| Personal data: customer name and phone | Step 1 | Like F-007. No new display locations added |

## Assumptions

| Assumption | Why |
|---|---|
| Overlapping sessions are skipped and reported. Other sessions are still created (BR-54) | Intake W2 leaves this open. The venue owner sees immediately which session is missing and enters it manually. Canceling the entire series loses available sessions |
| Number of weeks from 2 to 12 | One quarter is enough for regular customers. A larger number holds the court too long |
| Only venue owners book recurring sessions, via the phone booking form | Intake W2 |
| No notifications sent | Phone bookings in F-007 do not send notifications |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Overlapping sessions: skip and report, or cancel the entire series? Default: skip and report | You | none |
| Maximum number of weeks. Default: 12 | You | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
