---
style: ste80
lang: en
---

# F-015: Financial dashboard for venue owners

Status: accepted
Source:

- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`:
  - UC-12: "Owner: View revenue and court hours".
  - Acceptance UC-12: "In a week there are 10 1-hour bookings at 120,000 VND, and 8 bookings are marked as "paid at venue". Weekly revenue is 960,000 VND".
  - Table "Constraints": "Charts: Recharts (M1 proposal)".
  - Table "Quality": "Screen width 390px and above".
  - Section "Assumptions": "Launch order: UC-1, UC-10, UC-11 → UC-2 to UC-6 → UC-7 to UC-9 → UC-14 → UC-12, UC-13".
- `docs/en/requirements/2026/10/2026-10-16-use-cases.md`:
  - UC-12: View financial dashboard.
  - Normal Flow: 1. The owner selects a venue and a time period (day, week, or month). 2. The system displays the metrics and charts.
  - Alternative Flow 12.1: Mark as paid: the owner marks a booking as "paid at venue". The system includes that booking in revenue (BR-21).
  - Exceptions 12.0.E1: No bookings in the time period: the system displays 0.
- `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-4: Peak hours start at 17:00 and end at 22:00.
  - BR-21: Revenue only counts "Confirmed" bookings marked as "paid at venue".
  - BR-23: An owner only views and edits data of the venues they manage.
  - BR-25: Money is an integer in VND.
  - BR-27: Time is displayed in the `Asia/Ho_Chi_Minh` timezone.
- `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`:
  - `Booking.paidAtVenue`: Owner collected payment at venue, boolean, default false (BR-21).
  - `Booking.priceTotal`: Booking price calculated at booking time, money (VND).
  - `Booking.status`: enum `CONFIRMED`, `CANCELLED`, `REJECTED`, `PENDING`, `EXPIRED`.
  - `Court`: `venueId`, `priceNormal`, `pricePeak`.
  - `Venue`: `ownerId`, `opensAt`, `closesAt`.

## Goal

An owner can view revenue, booked hours, occupancy rate, peak hours, cancellation rate, and returning customers of their venue by day, week, or month, and mark a booking as paid at venue.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Full-page dashboard for Admin (UC-13) | UC-13 is dedicated to the Admin role with system-wide metrics; separated to keep the pull request small | F-016 (Admin dashboard) |
| Detailed 7x24 heatmap chart by hour and day of week | Requires calculating a 168-cell hour matrix and a dedicated heatmap UI configuration; deferred to keep the pull request under 400 lines | Advanced slice after v1 |
| Detailed breakdown statistics per court (`courtBreakdown`) | Intake UC-12 prioritizes the venue overview; per-court breakdown is separated to reduce complexity | Slice after an owner has more than 5 courts |
| Online payment or payment gateway integration | Intake states that the first version does not collect money through the app | Later version |
| Export reports to Excel or PDF files | Intake does not require file export functionality in v1 | When requested |

## Acceptance criteria

Common sample data:
- Owner "Bình" (`0912345678`) manages "Badminton A" (`venueId` = `VA`).
- "Badminton A" has 2 courts: "Court 1" (`S1`) and "Court 2" (`S2`).
- Opening hours: `opensAt` = 360 (06:00), `closesAt` = 1380 (23:00) -> 17 opening hours per day.
- Prices: normal hours 80,000 VND/h, peak hours 120,000 VND/h (17:00 - 22:00).
- Owner "Dũng" (`0912345679`) manages "Badminton B" (`venueId` = `VB`).
- Customers: "An" (`0901234567`), "Chi" (`0901234568`).
- Test week: from Monday 16/11/2026 to Sunday 22/11/2026 (`Asia/Ho_Chi_Minh`).
- Filter the time period by the booking's `startAt` converted to the `Asia/Ho_Chi_Minh` timezone.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | During the week 16/11–22/11/2026, "Badminton A" has 10 CONFIRMED 1-hour bookings at 120,000 VND. Bình marks 8 bookings `paidAtVenue = true` and 2 bookings `paidAtVenue = false` | Bình calls `GET /api/owner/venues/VA/financials?period=week&date=2026-11-20` | The API returns 200 with `revenue = 960000`, `totalBookings = 10`, `paidBookings = 8`, `unpaidBookings = 2`, `bookedHours = 10` |
| AC-2 | Bình owns "Badminton A" (2 courts, open 17 hours/day = 34 court-hours/day). On 20/11/2026 there are 2 CONFIRMED 1-hour bookings (total 2 court-hours) | Bình calls `GET /api/owner/venues/VA/financials?period=day&date=2026-11-20` | The API returns 200 with `bookedHours = 2`, `openingHours = 34`, `occupancyRate = 0.0588` (2 / 34 rounded to 4 decimal places) |
| AC-3 | On 20/11/2026, there is 1 CONFIRMED booking 15:00–16:00 (1 normal hour), 1 CONFIRMED booking 18:00–19:00 (1 peak hour 17:00–22:00), and 1 CONFIRMED booking 16:30–17:30 (0.5 normal hours, 0.5 peak hours) | Bình calls `GET /api/owner/venues/VA/financials?period=day&date=2026-11-20` | The API returns 200 with `peakHours = 1.5`, `normalHours = 1.5` |
| AC-4 | During the week there are 10 bookings created: 6 CONFIRMED, 2 CANCELLED, 2 REJECTED | Bình calls `GET /api/owner/venues/VA/financials?period=week&date=2026-11-20` | The API returns 200 with `totalBookings = 10`, `cancelledBookings = 2`, `rejectedBookings = 2`, `cancellationRate = 0.2`, `rejectionRate = 0.2` |
| AC-5 | In November 2026, An makes 3 CONFIRMED bookings with phone `0901234567`, Chi makes 1 CONFIRMED booking with phone `0901234568`, and 1 phone booking has no phone number | Bình calls `GET /api/owner/venues/VA/financials?period=month&date=2026-11-20` | The API returns 200 with `totalCustomers = 2`, `returningCustomers = 1` (An has 2 or more bookings; the booking without a phone number is ignored) |
| AC-6 | During the week there are no bookings at "Badminton A" | Bình calls `GET /api/owner/venues/VA/financials?period=week&date=2026-11-20` | The API returns 200 with `revenue = 0`, `bookedHours = 0`, `occupancyRate = 0`, `totalBookings = 0`, `cancellationRate = 0`, `rejectionRate = 0`, and all `chartData` days have value 0 |
| AC-7 | Dũng is the owner of "Badminton B". Bình is the owner of "Badminton A" | Dũng calls `GET /api/owner/venues/VA/financials?period=week&date=2026-11-20` | The API returns 404 "Venue not found" (to avoid leaking venue information per `OwnerVenuesController` standard). Unauthenticated guests receive 401 |
| AC-8 | Booking B of "Badminton A" has status CONFIRMED, initially `paidAtVenue = false` | Bình calls `PATCH /api/owner/bookings/<B>/paid` with `{ paidAtVenue: true }` | The API executes in a transaction with lock order `Venue` FOR SHARE -> `Court` FOR UPDATE, and returns 200 `{ id: B, paidAtVenue: true }`. Calling the financial dashboard again shows revenue increased accordingly |
| AC-9 | Booking B is in status CANCELLED or REJECTED | Bình calls `PATCH /api/owner/bookings/<B>/paid` with `{ paidAtVenue: true }` | The API returns 400 "Only mark paid for confirmed bookings" |
| AC-10 | Dũng calls to update payment for booking B belonging to Bình's venue | Dũng calls `PATCH /api/owner/bookings/<B>/paid` | The API returns 404 "Booking not found" (to avoid leaking booking existence). Unauthenticated guests receive 401 |
| AC-11 | Web: Bình logs in with role OWNER and opens the "Revenue" tab. Selects the "Week" time period | Bình views the dashboard screen on desktop and mobile (390px) | Web displays metric cards (Revenue, Booked hours, Occupancy rate, Cancellation rate, Returning customers) and a Recharts chart with weekday labels |
| AC-12 | Web: In the owner booking list (`OwnerRequests`), each confirmed booking displays payment status and a "Paid at venue" toggle or button | Bình clicks to toggle payment status on a CONFIRMED booking | Web sends `PATCH /api/owner/bookings/<B>/paid` and updates the UI immediately |

## Contract

1. File `packages/shared/src/finance.ts`:

- Query schema `FinancialQuerySchema`:
  ```ts
  period: z.enum(['day', 'week', 'month']).default('week')
  date: z.string().regex(/^\d{4}-\d{2}-\d{2}$/).optional()
  ```

- Schema `FinancialChartPoint`:
  ```ts
  label: z.string() // e.g. "T2 16/11", "T3 17/11" hoặc "08:00"
  revenue: z.number().int().nonnegative() // VND
  bookedHours: z.number().nonnegative() // hours
  bookingCount: z.number().int().nonnegative()
  ```

- Schema `FinancialDashboardView`:
  ```ts
  venueId: z.string().uuid()
  venueName: z.string()
  period: z.enum(['day', 'week', 'month'])
  date: z.string() // YYYY-MM-DD
  startDate: z.string() // ISO
  endDate: z.string() // ISO
  revenue: z.number().int().nonnegative() // VND (CONFIRMED + paidAtVenue=true)
  totalBookings: z.number().int().nonnegative()
  paidBookings: z.number().int().nonnegative()
  unpaidBookings: z.number().int().nonnegative() // CONFIRMED + paidAtVenue=false
  bookedHours: z.number().nonnegative()
  openingHours: z.number().nonnegative()
  occupancyRate: z.number().min(0).max(1)
  peakHours: z.number().nonnegative()
  normalHours: z.number().nonnegative()
  cancelledBookings: z.number().int().nonnegative()
  rejectedBookings: z.number().int().nonnegative()
  cancellationRate: z.number().min(0).max(1)
  rejectionRate: z.number().min(0).max(1)
  totalCustomers: z.number().int().nonnegative()
  returningCustomers: z.number().int().nonnegative()
  chartData: z.array(FinancialChartPoint)
  ```

- Schema `UpdatePaidAtVenueSchema`:
  ```ts
  paidAtVenue: z.boolean()
  ```

- Schema `PaidAtVenueResponse`:
  ```ts
  id: z.string().uuid()
  paidAtVenue: z.boolean()
  ```

2. File `packages/shared/src/booking.ts`:
- Add field `paidAtVenue: z.boolean()` to `OwnerBookingView`.

3. Endpoints:
- `GET /api/owner/venues/:id/financials?period=...&date=...`:
  - 200: `FinancialDashboardView`
  - 400: Invalid `period` or `date` format
  - 401: Unauthenticated
  - 404: "Venue not found" (if the venue does not exist or does not belong to the owner)
- `PATCH /api/owner/bookings/:id/paid`:
  - Body: `{ paidAtVenue: boolean }`
  - 200: `PaidAtVenueResponse`
  - 400: "Only mark paid for confirmed bookings" (if the booking is not in CONFIRMED status)
  - 401: Unauthenticated
  - 404: "Booking not found" (if the booking does not exist or does not belong to the owner's venue)

## Data

The `Booking` table already has the `paidAtVenue Boolean @default(false)` column from the F-002 migration (`apps/api/prisma/schema.prisma:117`).
Add an index to support filtering queries by time period on a court:
- `@@index([courtId, startAt])` in `apps/api/prisma/schema.prisma` with migration `20261019120000_f015_financial_index`.

## Build order

| # | Step | Branch | Paths | Tests |
|---|---|---|---|---|
| 1 | Contract and schema | `feat/77-1-financial-contract-schema` | `packages/shared/src/finance.ts`, `packages/shared/src/finance.test.ts`, `packages/shared/src/booking.ts`, `packages/shared/src/booking.test.ts`, `packages/shared/src/index.ts`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/20261019120000_f015_financial_index/migration.sql`, `apps/api/prisma/migration.test.ts`, `apps/api/src/modules/bookings/bookings.service.ts` | Contract tests `packages/shared`, migration test |
| 2 | Server API | `feat/77-2-financial-api` | `apps/api/src/modules/finance/finance.service.ts`, `apps/api/src/modules/finance/finance.controller.ts`, `apps/api/src/modules/finance/finance.module.ts`, `apps/api/src/modules/bookings/bookings.service.ts`, `apps/api/src/modules/bookings/bookings.controller.ts`, `apps/api/src/app.module.ts`, `apps/api/src/modules/finance/finance.e2e.test.ts` | AC-1 to AC-10 e2e tests |
| 3 | Screen | `feat/77-3-financial-screens` | `apps/web/package.json`, `apps/web/src/features/finance/FinancialDashboard.tsx`, `apps/web/src/features/finance/FinancialDashboard.test.tsx`, `apps/web/src/features/bookings/OwnerRequests.tsx`, `apps/web/src/features/bookings/OwnerRequests.test.tsx`, `apps/web/src/app/App.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/app/styles.css` | AC-11, AC-12 web tests |

## Edit boundaries

- May edit:
  - `docs/en/briefs/2026/10/2026-10-19-F-015-dashboard-tai-chinh-chu-san.md`
  - `packages/shared/src/finance.ts`
  - `packages/shared/src/finance.test.ts`
  - `packages/shared/src/booking.ts`
  - `packages/shared/src/booking.test.ts`
  - `packages/shared/src/index.ts`
  - `apps/api/prisma/schema.prisma`
  - `apps/api/prisma/migrations/*`
  - `apps/api/prisma/migration.test.ts`
  - `apps/api/src/modules/finance/*`
  - `apps/api/src/modules/bookings/bookings.controller.ts`
  - `apps/api/src/modules/bookings/bookings.service.ts`
  - `apps/api/src/app.module.ts`
  - `apps/web/package.json`
  - `pnpm-lock.yaml`
  - `apps/web/src/features/finance/*`
  - `apps/web/src/features/bookings/OwnerRequests.tsx`
  - `apps/web/src/features/bookings/OwnerRequests.test.tsx`
  - `apps/web/src/app/App.tsx`
  - `apps/web/src/app/App.test.tsx`
  - `apps/web/src/app/styles.css`
  - `PROGRESS.md`
- Leave unchanged without approval:
  - `apps/api/src/modules/auth/*`
  - `apps/api/src/modules/matches/*`
  - `apps/api/src/modules/notifications/*`

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Miscalculating revenue or violating BR-21 | `finance.service.ts` | Only count `CONFIRMED` bookings with `paidAtVenue = true`. Test AC-1 matches the Intake Acceptance UC-12 example |
| Deadlock or race condition when updating `paidAtVenue` | `bookings.service.ts` (`PATCH /api/owner/bookings/:id/paid`) | Strictly follow lock order: `lockVenueOf` FOR SHARE -> Court FOR UPDATE -> Booking update. Atomic check `WHERE id = :id AND status = 'CONFIRMED'`. Include e2e test calling concurrently with cancellation |
| Exposing another owner's venue or booking (BR-23) | `finance.controller.ts`, `bookings.controller.ts` | Return 404 "Venue not found" / "Booking not found" when the account does not own the venue. Test AC-7, AC-10 |
| Date and timezone drift when grouping by week/month (BR-27) | `finance.service.ts` | Convert all timestamps to the `Asia/Ho_Chi_Minh` timezone before determining start/end boundaries |
| Recharts ResponsiveContainer sizing error in Vitest JSDOM | `FinancialDashboard.test.tsx` | Mock `ResizeObserver` or `ResponsiveContainer` in the jsdom test environment to avoid 0x0 dimensions |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| None | — | — |

## Done when

- Every AC from AC-1 to AC-12 has a test with its corresponding name and passes.
- The `pnpm check` command passes with no errors.
- Reviewer and Rule Reviewer complete with no medium or higher severity findings remaining.
