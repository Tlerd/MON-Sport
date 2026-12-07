---
style: ste80
lang: en
---

# F-016: Site-wide Admin Dashboard

Status: accepted
Source:

- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`:
  - UC-13: "View site-wide dashboard (proposed M2)".
  - Section UC-13 lists five metric groups:
    - Account count by role.
    - New users and active users per week.
    - Booking count and match count per venue.
    - Average time for a venue owner to confirm a request.
    - Rate of requests that expire because the venue owner does not confirm.
  - Acceptance UC-13: "There are 3 venue owners and 40 users. The admin dashboard shows 3 venue owners and 40 users".
  - Section "Assumptions": "Launch order: UC-1, UC-10, UC-11 → UC-2 to UC-6 → UC-7 to UC-9 → UC-14 → UC-12, UC-13".
- `docs/en/requirements/2026/10/2026-10-16-use-cases.md`:
  - UC-13: PRE-13 admin is logged in. POST-13 does not change data. Normal Flow: admin opens the dashboard, and the system shows the metrics and charts.
  - Assumptions of UC-13: active users are counted by bookings and matches in the week (Assumption 4).
- `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-8: When the confirmation deadline passes and the venue owner has not confirmed, the booking moves to "Expired".
  - BR-16: When a booking expires, the match on that booking is cancelled.
  - BR-22: Admin does not confirm and does not cancel bookings.
  - BR-27: Displayed times use the `Asia/Ho_Chi_Minh` timezone.
- `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`:
  - `User`: `role`, `lockedAt`, `deletedAt`, `createdAt`.
  - `Booking`: `status`, `source`, `confirmedAt`, `confirmDeadline`, `createdAt`, `startAt`, `courtId`.
  - `Match`: `bookingId`, `status`, `hostId`, `createdAt`.
  - `MatchPlayer`: `userId`, `joinedAt`.

## Goal

Admin can view site-wide metrics for one week: accounts, new and active users, bookings and matches per venue, confirmation time, and expiry rate. The dashboard does not change data.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Select a date range or month | Intake only asks for "weekly" metrics | When admin requests it |
| Time-series charts | The dashboard only has metrics for one week. Stat cards and a table by venue are enough for v1 | When admin needs to compare multiple weeks |
| `lastLoginAt` column or activity log table | Needs a schema change and stores personal data (Law 91/2025). The "active" definition uses existing data | After the user decides item 10 of `PROGRESS.md` |
| List or phone numbers of individual users | The dashboard only shows aggregate numbers. Reduces exposure of personal data | Not planned |
| Change data from the dashboard (confirm, cancel, lock) | POST-13 and BR-22 | Not planned |
| Move overdue bookings to `EXPIRED` when admin opens the dashboard | Writing data breaks POST-13. The dashboard computes overdue status without writing | Not planned |
| Update `finance.service.ts` to use shared date helpers | Money module, outside this slice | Later cleanup slice |

## Assumptions

Intake leaves these points open. The brief chooses the safer option. The user can change them later.

1. **Week** runs from Monday 00:00 to Sunday 23:59:59.999 in `Asia/Ho_Chi_Minh` (BR-27), like F-015. The `date` parameter picks a day in the week. The default is today according to `Clock`. All date calculations go through `packages/shared/src/booking-time.ts`.
2. **Account count by role** counts every `User` with `deletedAt` null, including locked accounts. It does not depend on the week.
3. **New users** are `User` records with `role` = `USER`, `deletedAt` null, and `createdAt` in the week.
4. **Active users** are `User` records with `role` = `USER` who do at least one of these actions in the week. Each user is counted once.
   - Create an `APP` booking (`source` = `APP`, `Booking.createdAt`).
   - Join a match (`MatchPlayer.joinedAt`).
   - Open a match (`Match.createdAt`).

   The user finalized this counting method on 2026-10-23 ("follow the current way"). The system does not record login times yet.
5. **Venue booking count** counts `CONFIRMED` bookings with `startAt` in the week. **Venue match count** counts `Match` records with `status` other than `CANCELLED`, whose booking has `startAt` in the week, and that booking is not overdue (Assumption 7). Both group by `Court.venueId`. Venues with no activity still appear, with count 0.
6. **Average confirmation time** is the average of `confirmedAt - createdAt`. The unit is minutes, rounded to an integer. The sample includes bookings with `source` = `APP`, `confirmedAt` not null, and `createdAt` in the week. If there are no such bookings, the value is `null`.
7. **Overdue** means `status` = `EXPIRED`, or `status` = `PENDING` with `confirmDeadline` earlier than `now` of `Clock`. The system only moves status to `EXPIRED` when someone reads or writes (`expireBookings`). Bookings of a venue owner who does not open the app stay `PENDING` in the database. The dashboard computes overdue status with this formula and writes nothing.

   **Expiry rate** is the number of overdue `source` = `APP` bookings divided by the number of `source` = `APP` bookings that are `CONFIRMED`, `REJECTED`, or overdue, with `createdAt` in the week. Non-overdue `PENDING` and `CANCELLED` bookings are excluded from the denominator. If the denominator is 0, the rate is 0. Round to 4 decimal places.

## Acceptance criteria

Shared sample data:
- Admin "Quản trị" (`0900000001`). Venue owners "Bình" (`0912345678`) and "Dũng" (`0912345679`).
- "Cầu lông A" (`VA`, owner Bình) and "Cầu lông B" (`VB`, owner Dũng).
- `USER` accounts: "An", "Chi", "Lan".
- Test week: Monday 16/11/2026 to Sunday 22/11/2026 (`Asia/Ho_Chi_Minh`). Query date: `2026-11-20`. Test `Clock` is set to `2026-11-20T05:00:00Z`, unless an AC states otherwise.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | System has 1 admin, 3 venue owners, 40 `USER` accounts (1 locked), and 1 `USER` with `deletedAt` | Admin calls `GET /api/admin/stats?date=2026-11-20` | 200 with `accounts` = `{ ADMIN: 1, OWNER: 3, USER: 40 }`. The locked user is counted in 40. The deleted user is not counted |
| AC-2 | 5 `USER` accounts have `createdAt` in week 16–22/11, including 1 created at `2026-11-15T17:30:00Z` (00:30 on 16/11 Vietnam time). 2 `USER` accounts created on 15/11 and 23/11. 1 `OWNER` created on 18/11 | Admin calls as in AC-1 | `newUsers` = 5 (only `USER` in the week) |
| AC-3 | An creates an `APP` booking on 17/11. Chi joins a match on 18/11 (`MatchPlayer.joinedAt`). Lan opens a match on 19/11. An also joins a match on 20/11. Another `USER` is only active on 25/11 | Admin calls as in AC-1 | `activeUsers` = 3 (An, Chi, Lan). An is counted once. The user outside the week is not counted |
| AC-4 | "Cầu lông A" has 4 `CONFIRMED` bookings with `startAt` in the week, 1 `CANCELLED` booking in the week, 1 `CONFIRMED` booking with `startAt` on 25/11. There are 3 `Match` records in the week: 1 `OPEN` on a `CONFIRMED` booking, 1 `CANCELLED`, and 1 `OPEN` on a `PENDING` booking with `confirmDeadline` on 17/11. "Cầu lông B" has none | Admin calls as in AC-1 | `venues` has 2 items, sorted by name. "Cầu lông A": `bookingCount` = 4, `matchCount` = 1. "Cầu lông B": `bookingCount` = 0, `matchCount` = 0 |
| AC-5 | 3 `APP` bookings have `createdAt` in the week and are confirmed, with `confirmedAt - createdAt` of 10, 20, and 45 minutes. 1 `PHONE` booking confirmed after 600 minutes | Admin calls as in AC-1 | `avgConfirmMinutes` = 25 (average 25 minutes). The `PHONE` booking is not counted |
| AC-6 | 10 `APP` bookings have `createdAt` in the week: 6 `CONFIRMED`, 2 `REJECTED`, 1 `EXPIRED`, 1 `PENDING` with `confirmDeadline` on 17/11 (overdue, status not yet updated). Also 3 non-overdue `PENDING` and 4 `CANCELLED` | Admin calls as in AC-1 | `expiryRate` = 0.2 (2 / 10) |
| AC-7 | The week has no bookings | Admin calls as in AC-1 | 200 with `avgConfirmMinutes` = `null`, `expiryRate` = 0, and all `bookingCount` and `matchCount` = 0 |
| AC-8 | A `USER`, an `OWNER`, and an unauthenticated guest | Each calls `GET /api/admin/stats` | `USER` and `OWNER` receive 403. Guest receives 401 |
| AC-9 | Invalid `date` parameter: `2026-13-45`, `abc`, or `2026-02-30` | Admin calls `GET /api/admin/stats?date=<value>` | 400 "Invalid query parameter" |
| AC-10 | Data includes 1 overdue `PENDING` booking with 1 `OPEN` `Match`, plus other bookings, matches, and players | Admin calls `GET /api/admin/stats`. Test snapshots all `User`, `Booking`, `Match`, `MatchPlayer` rows before and after | Both snapshots match (`toEqual`). Booking stays `PENDING` and match stays `OPEN` (POST-13) |
| AC-11 | One `CONFIRMED` booking at `2026-11-22T23:30:00+07:00` and one `CONFIRMED` booking at `2026-11-23T00:00:00+07:00` | Admin calls as in AC-1 | The 23:30 Sunday booking counts toward the week's `bookingCount`. The 00:00 Monday booking does not count |
| AC-12 | `Clock` is set to `2026-11-22T17:30:00Z` (00:30 Monday 23/11 Vietnam time) | Admin calls `GET /api/admin/stats` without `date` | `date` = `2026-11-23`, `weekStart` = `2026-11-23`, `weekEnd` = `2026-11-29` |
| AC-13 | Web: admin is logged in. `AdminPanel` has two tabs: "Accounts and venues" (default, containing existing sections) and "Metrics" | Admin opens the "Metrics" tab | Web shows stat cards for accounts by role, new users, active users, average confirmation time, expiry rate, and the table of bookings and matches by venue. A `null` value shows "No data yet". A response that does not match `AdminStatsView` shows an error message without crashing the screen |
| AC-14 | Web: the "Metrics" tab currently shows week 16/11–22/11/2026 | Admin clicks "Previous week" | Web calls the API with `date` shifted back 7 days (`2026-11-13`), discards stale results from older requests, and shows the label `09/11 – 15/11/2026` |

## Contract

1. File `packages/shared/src/booking-time.ts` (existing) adds pure functions, with tests in `booking-time.test.ts`. All use `Asia/Ho_Chi_Minh` (BR-27):
   - `vnDateString(at: Date): string` returns `YYYY-MM-DD`.
   - `isRealDate(ymd: string): boolean` returns `false` for `2026-02-30`, `2026-13-45`, and `abc`. It never throws on any string.
   - `addDaysYmd(ymd: string, days: number): string`.
   - `vnWeekRange(ymd: string): { weekStart: string; weekEnd: string; from: Date; to: Date }`. `from` is 00:00 Monday. `to` is 00:00 next Monday, exclusive. Queries filter with `gte: from, lt: to`.

2. File `packages/shared/src/admin-stats.ts` (new), exported from `packages/shared/src/index.ts`:

- `AdminStatsQuerySchema`:
  ```ts
  date: z.string().regex(/^\d{4}-\d{2}-\d{2}$/).refine(isRealDate).refine(d => d >= '2000-01-01' && d <= '2999-12-31').optional()
  ```
  The year bound prevents far-out dates from making the week helper return invalid strings.

- `AdminVenueStat`:
  ```ts
  venueId: z.string().uuid()
  venueName: z.string()
  bookingCount: z.number().int().nonnegative()
  matchCount: z.number().int().nonnegative()
  ```

- `AdminStatsView`:
  ```ts
  date: z.string() // YYYY-MM-DD, date used
  weekStart: z.string() // YYYY-MM-DD, Monday
  weekEnd: z.string() // YYYY-MM-DD, Sunday
  accounts: z.object({ ADMIN: int, OWNER: int, USER: int }) // each int nonnegative
  newUsers: z.number().int().nonnegative()
  activeUsers: z.number().int().nonnegative()
  avgConfirmMinutes: z.number().int().nonnegative().nullable()
  expiryRate: z.number().min(0).max(1)
  venues: z.array(AdminVenueStat) // sorted by venueName
  ```

3. Endpoint `GET /api/admin/stats?date=YYYY-MM-DD`:
   - 200: `AdminStatsView`
   - 400: `date` has invalid format or is not a real date
   - 401: not logged in
   - 403: not `ADMIN`

## Data

No schema change and no new migration. All metrics come from existing columns.

- Use Prisma `groupBy` and `count` for counts.
- One `$queryRaw` is allowed for two metrics: `AVG(EXTRACT(EPOCH FROM "confirmedAt" - "createdAt"))` and `COUNT(DISTINCT ...)` over a `UNION` of the three sources.
- Index `Booking(courtId, startAt)` from F-015 serves the per-venue query.
- `User.createdAt` and `Booking.createdAt` do not have dedicated indexes.

The v1 scale is about 40 users and a few hundred bookings per week. Sequential scans are fast enough.

The service reads `now` from `Clock` (like `finance.service.ts`). The service does not call `expireBookings` and writes nothing.

## Build order

| # | Step | Branch | Paths | Tests |
|---|---|---|---|---|
| 1 | Contract and date helpers | `feat/<issue>-1-admin-stats-contract` | `packages/shared/src/booking-time.ts`, `packages/shared/src/booking-time.test.ts`, `packages/shared/src/admin-stats.ts`, `packages/shared/src/admin-stats.test.ts`, `packages/shared/src/index.ts`, `PROGRESS.md` | Unit tests for date helpers (week boundaries, leap years, `2026-02-30`, `2026-13-45`, `abc`). Contract tests for `AdminStatsQuerySchema` and `AdminStatsView` |
| 2 | Server API | `feat/<issue>-2-admin-stats-api` | `apps/api/src/modules/admin/stats.controller.ts`, `apps/api/src/modules/admin/stats.service.ts`, `apps/api/src/modules/admin/admin.module.ts`, `apps/api/src/modules/admin/stats.e2e.test.ts`, `PROGRESS.md` | AC-1 to AC-12 e2e |
| 3 | Screen | `feat/<issue>-3-admin-stats-screen` | `apps/web/src/features/admin/AdminStats.tsx`, `apps/web/src/features/admin/AdminStats.test.tsx`, `apps/web/src/features/admin/AdminPanel.tsx`, `apps/web/src/features/admin/AdminPanel.test.tsx`, `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-13, AC-14 web tests. F-003 AC-26 and AC-27 tests still pass. Check 390px viewport with the `verify-flow` skill report and screenshots |

## Edit boundaries

- May edit:
  - `docs/en/briefs/2026/10/2026-10-20-F-016-dashboard-admin-toan-trang.md`
  - `packages/shared/src/booking-time.ts`
  - `packages/shared/src/booking-time.test.ts`
  - `packages/shared/src/admin-stats.ts`
  - `packages/shared/src/admin-stats.test.ts`
  - `packages/shared/src/index.ts`
  - `apps/api/src/modules/admin/stats.controller.ts`
  - `apps/api/src/modules/admin/stats.service.ts`
  - `apps/api/src/modules/admin/stats.e2e.test.ts`
  - `apps/api/src/modules/admin/admin.module.ts`
  - `apps/web/src/features/admin/AdminStats.tsx`
  - `apps/web/src/features/admin/AdminStats.test.tsx`
  - `apps/web/src/features/admin/AdminPanel.tsx`
  - `apps/web/src/features/admin/AdminPanel.test.tsx`
  - `apps/web/src/app/styles.css`
  - `PROGRESS.md` (update "Next step" at each step. Item 10 of "Open decisions" goes in the brief's pull request)
- Leave unchanged without approval:
  - `apps/api/prisma/*`
  - `apps/api/src/modules/auth/*`
  - `apps/api/src/modules/bookings/*`
  - `apps/api/src/modules/finance/*`
  - `apps/api/src/modules/matches/*`
  - `apps/api/src/modules/notifications/*`
  - `apps/api/src/modules/admin/accounts.controller.ts`
  - `apps/api/src/modules/admin/venues.controller.ts`
  - `apps/web/src/app/App.tsx` and `apps/web/src/app/App.test.tsx` (the default tab keeps existing content, so these tests do not change)
  - `docs/en/requirements/*`

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| `OWNER` or `USER` reads site-wide metrics (BR-22, authorization) | `stats.controller.ts` | `@Roles('ADMIN')` with `SessionGuard`, like `accounts.controller.ts`. Test AC-8 |
| Personal data exposure | `AdminStatsView` | View only has aggregate numbers, no names or phone numbers. Contract test checks that the view has no phone field. Reviewer checks `stats.service.ts` for personal data |
| Expiry count lower than reality because expiration runs lazily (BR-8, BR-16) | `stats.service.ts` | Compute overdue with `confirmDeadline < now`, independent of stored status. Test AC-4 and AC-6 |
| Dashboard writes data (breaks POST-13) | `stats.service.ts` | Do not call `expireBookings`. Test AC-10 compares snapshots of all rows |
| Week and timezone skew (BR-27) | `booking-time.ts`, `stats.service.ts` | All date bounds go through `booking-time.ts` helpers. Test AC-2, AC-11, AC-12 |
| Miscounting (deleted users, duplicate active users, mixing `PHONE` bookings) | `stats.service.ts` | Test AC-1 to AC-7. Active users grouped with `COUNT(DISTINCT userId)` |
| Heavy queries when data grows | `stats.service.ts` | Use aggregate queries. v1 scale is small. Note in PR if indexes are needed later |

This brief does not touch money, locks, schema, or new personal data. A standard Reviewer round is enough. The `rule-review` skill is not required.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Which actions define "active users" (Assumption 4), and should login times be tracked (requiring a `lastLoginAt` column)? Item 10 of `PROGRESS.md` records this question | User | Blocks no AC. Uses Assumption 4 for now |
| Should the expiry rate include bookings `CANCELLED` after being confirmed (Assumption 7)? | User | Blocks no AC |

## Done when

- Every AC from AC-1 to AC-14 has a test whose name starts with its label and passes.
- `pnpm check` passes without errors.
- Reviewer finishes with no medium or higher findings remaining.
