---
style: ste80
lang: en
---

# F-026: Owner revenue tab on the mobile app

Status: accepted
Source: `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md` (step 6, table "Tabs by role": Revenue), UC-12, BR-23, BR-27. `docs/en/briefs/2026/10/2026-10-19-F-015-dashboard-tai-chinh-chu-san.md` (API `GET /api/owner/venues/:id/financials` and `PATCH /api/owner/bookings/:id/paid`). `docs/en/briefs/2026/11/2026-11-05-F-025-app-mobile-chu-san-lich-san.md` (template for owner screens). `DESIGN.md`. User assigned autonomous work on 2026-11-06 ("tiếp tục").

## Goal

An owner opens the "Revenue" tab on `/app/chu-san/doanh-thu`. The owner selects a venue and a Day, Week, or Month period, then views revenue and the metrics of UC-12. The owner marks confirmed bookings as "Paid". Verify with `verify-flow --app mobile` at 360px and 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Change API or schema | `GET /api/owner/venues/:id/financials`, `PATCH /api/owner/bookings/:id/paid`, and `GET /api/owner/bookings` are sufficient (F-015, F-007) | Not needed |
| Peak-hour heatmap by day of week and hour | API does not return data by day of week and hour yet. Requires API change | Later brief, when the project owner requests |
| Booked hours and occupancy rate per court | API only returns venue totals. Requires changing API, shared, web, and app (HUMAN_DECISIONS.md, 39) | When the project owner requests |
| Charting library (`recharts`) | Mobile app keeps bundle small. Bars are drawn with CSS | Not planned |
| Export revenue file | UC-12 does not require it | Not planned |
| Cancel booking, enter booking, edit prices | Belongs to the Court schedule tab and web | Not needed |
| Change `apps/web` | Web works correctly | Not needed |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

All times and dates are in `Asia/Ho_Chi_Minh`. Tests write times with an offset, for example `2026-11-06T15:10:00+07:00`, because CI runs in UTC (BR-27). The fake clock for the tests is `2026-11-06T15:10:00+07:00`. A week runs from Monday to Sunday, as in F-015.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | An owner (`OWNER`) has a venue "Badminton A". `GET /api/owner/venues/VA/financials?period=week&date=2026-11-06` returns `revenue` 960000, `totalBookings` 13 (10 `CONFIRMED`, 2 `CANCELLED`, 1 `REJECTED`), `paidBookings` 8, `unpaidBookings` 2, `cancelledBookings` 2, `rejectedBookings` 1. The API also returns `bookedHours` 10, `occupancyRate` 0.25, `cancellationRate` 0.1538, `rejectionRate` 0.0769, `totalCustomers` 5, `returningCustomers` 2, `startDate` `2026-11-01T17:00:00.000Z`, `endDate` `2026-11-08T16:59:59.999Z` (API returns UTC timestamps, not dates), and `chartData` with 7 points | Open the tab | Calls the API above once with `period=week` and `date=2026-11-06`. The "Week" chip is selected. The heading shows "Week 02/11–08/11/2026". The "Revenue" card shows "960.000đ" and "8 paid · 2 unpaid". The metric cards show "Booked hours 10 hours", "Occupancy 25%", "Cancelled 15%", "Rejected 8%", "Returning customers 2/5". The app converts `startDate` and `endDate` to Vietnam date/time using `vnDateString(new Date(...))`, without string slicing |
| AC-2 | Same as AC-1 | Tap the "Day" chip, then "Month" | Each tap calls the API once with `period=day` then `period=month` and `date=2026-11-06`. The heading shows "Friday, 06/11/2026" then "Month 11/2026". The selected chip has `aria-pressed="true"` |
| AC-3 | Same as AC-1, "Week" chip, today is 2026-11-06 | Tap "Previous period" twice, then "Next period" once | The API request date changes to 2026-10-30, 2026-10-23, 2026-10-30 in turn. For "Month", the date shifts by month. For "Day", the date shifts by day. When the screen returns to the period containing 2026-11-06, the "Next period" button is disabled (`disabled`) |
| AC-4 | `chartData` from AC-1 has 7 points "Mon 02/11" … "Sun 08/11" with `revenue` from 0 to 320000 | Open the tab | There are 7 bars. Each bar's height is `revenue` divided by the maximum `revenue`. A bar with `revenue` 0 still has a label. Each bar has `aria-label` "Mon 02/11: 120.000đ". Does not use `recharts` |
| AC-5 | Owner has 2 venues "Badminton A" and "Football B" | Open the tab, then tap the "Football B" chip | Venue chips are ordered by name. The first venue by name is selected. Tapping another chip calls the API for that venue. Owner with 1 venue: no venue chips |
| AC-6 | Same as AC-1. `GET /api/owner/bookings?status=CONFIRMED` returns 4 bookings: 3 bookings for "Badminton A" in 02/11–08/11 (2 unpaid, 1 paid) and 1 unpaid booking on 12/11 | Open the tab | The "Unpaid" section shows only the 2 unpaid bookings for the selected venue and period, sorted by `startAt`. Each row shows the court name (taken from `courts` of `GET /api/owner/venues`, because `OwnerBookingView` has no court name), time, price, customer name, and a "Paid" button at least 44px tall. The customer name is inside an element with `data-field="customer"`, and the phone number (if shown) has `data-field="phone"`, so live screenshots can mask them (BR-20). Tests check these attributes. The count matches `unpaidBookings` from the API, which is 2 |
| AC-7 | The "Unpaid" section from AC-6 | Tap "Paid" on the first row | The app sends one `PATCH /api/owner/bookings/:id/paid` with `{ "paidAtVenue": true }`. The button locks while waiting. When the API returns 200, the row disappears, and the app reloads the financials API. The "Revenue" card shows the new number from the API. Tapping twice in a row sends only one PATCH |
| AC-8 | Same as AC-7. The PATCH API returns in turn: 400 "Only confirmed bookings can be marked as paid", 404 "Booking not found", 409 "Request is being processed, please try again", network error | Tap "Paid" | 400 and 404: the app shows the API error text in an alert (`role="alert"`) above the "Unpaid" section, then reloads both the booking list and financials. The row may disappear. 409 and network error: the row stays, shows the API text (network error: "Could not update. Try again."), button unlocks, no reload. The app does not modify the revenue number itself |
| AC-9 | Switch chip from "Week" to "Month" while the "Week" load has not returned. Switch venue while the previous venue's load has not returned | The older load returns later | The app discards the stale result. The screen only shows the currently selected period and venue |
| AC-10 | Guest not signed in, `USER` account, or expired session (401) | Open `/app/chu-san/doanh-thu`, or tap "Paid" | Guest: sees "Sign in to view revenue" and a "Sign in" button. `USER`: app navigates to `/app/`. Neither calls owner APIs. 401: opens the re-sign-in sheet, and after signing in the screen reloads |
| AC-11 | One `GET /api/owner/venues` error. One `GET .../financials` error. One `GET /api/owner/bookings` error. Owner with no venues | Open the tab | Venues error: "Could not load" and a "Retry" button. Financials error: the metrics block shows "Could not load" and a "Retry" button, while chips and the "Unpaid" section remain usable. Bookings error: the "Unpaid" section shows "Could not load" and a "Retry" button. No venues: "You have no venues yet" |
| AC-12 | Period with no bookings: `revenue` 0, `totalBookings` 0, all rates 0, `chartData` all 0 | Open the tab | The "Revenue" card shows "0đ". All rates show "0%". The "Unpaid" section shows "No bookings to collect payment for". Chart bars are at least 2px tall and do not divide by 0 |
| AC-13 | Screen at 360px and 390px. Very long venue name and customer name | Tab is open | The page does not scroll horizontally. Every button and chip is at least 44px tall. Long text wraps. Metric cards are arranged in 2 columns |
| AC-14 | `verify-flow` flow `mobile-owner-revenue`: seeded owner opens "Revenue" at 360px and 390px | Flow runs | Flow opens the tab, selects "Month", sees the "Revenue" card and 5 metric cards, then takes screenshots. Live screenshots mask customer names and phone numbers (BR-20). The flow does not mark any booking as paid on live |
| AC-15 | `shiftPeriodDate(date, period, steps)` | Call with `2026-11-06`, `day`, -1. With `week`, +1. With `month`, -1. With `2026-03-31`, `month`, -1 | Returns `2026-11-05`, `2026-11-13`, `2026-10-06`, `2026-02-28` |
| AC-16 | `periodHeading(view)` | Call with `period` `week`, `startDate` `2026-11-01T17:00:00.000Z`, `endDate` `2026-11-08T16:59:59.999Z`. Then with `day`, `date` 2026-11-06. Then with `month`, `date` 2026-11-06 | Returns "Week 02/11–08/11/2026" (not "01/11"), "Friday, 06/11/2026", "Month 11/2026" |
| AC-17 | `unpaidInPeriod(bookings, startDate, endDate, courtIds)` | Call with `startDate` `2026-11-01T17:00:00.000Z`, `endDate` `2026-11-08T16:59:59.999Z`, and bookings: unpaid `CONFIRMED` at `2026-11-01T17:00:00.000Z` (00:00 on 02/11 Vietnam time), unpaid `CONFIRMED` at `2026-11-01T16:59:00.000Z` (outside period), paid `CONFIRMED`, on another court, `PENDING` | Returns only bookings with `CONFIRMED`, `paidAtVenue` false, `startAt` from `startDate` to `endDate` (comparing timestamps, not date strings), and `courtId` in the list, sorted by `startAt` ascending. Does not mutate the input array |
| AC-18 | `percent(rate)` | Call with 0, 0.004, 0.25, 0.125, 1 | Returns "0%", "<1%" (rate greater than 0 and less than 0.005), "25%", "13%", "100%" |

## Contract

No changes to `packages/shared` and no changes to the API.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `GET /api/owner/venues` | unchanged | none | 200 `VenueView[]`. Only the owner's venues (BR-23) |
| `GET /api/owner/venues/:id/financials?period=&date=` | unchanged | `period` `day`, `week`, or `month`. `date` `YYYY-MM-DD` | 200 `FinancialDashboardView`. 400 "Invalid financial query parameters". 404 "Venue not found". 401 |
| `GET /api/owner/bookings?status=CONFIRMED` | unchanged | none | 200 `OwnerBookingView[]` ordered by `startAt`, with `paidAtVenue`, `courtId`, `priceTotal`, `customer` |
| `PATCH /api/owner/bookings/:id/paid` | unchanged | `{ paidAtVenue: boolean }` | 200 `{ id, paidAtVenue }`. 400 "Only confirmed bookings can be marked as paid", "Invalid payment data", "Invalid data" (invalid id). 404 "Booking not found". 409 "Request is being processed, please try again". 401 |

`startDate` and `endDate` of `FinancialDashboardView` are UTC ISO timestamps (for example `2026-11-01T17:00:00.000Z`). Convert to Vietnam date using `vnDateString(new Date(...))` (BR-27). `GET /api/owner/venues/:id/financials` also returns 400 "Invalid data" when id is invalid.

The new code lives in `packages/client/src/owner-revenue.ts`: pure functions `shiftPeriodDate`, `periodHeading`, `unpaidInPeriod`, and `percent`. The screen reuses `Sheet`, `dayChipLabel`, `dayHeading`, `formatVnd`, `formatSlot`, `vnDateString`.

## Data

No changes. No new tables, no migrations.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Pure functions `shiftPeriodDate`, `periodHeading`, `percent`, and read-only Revenue screen: metrics, chart, venue and period chips. Router replaces `EmptyTab` of `chu-san/doanh-thu` | `packages/client/src/owner-revenue.ts`, `packages/client/src/owner-revenue.test.ts`, `packages/client/src/index.ts`, `apps/mobile/src/features/owner/RevenueScreen.tsx`, `apps/mobile/src/features/owner/RevenueScreen.test.tsx`, `apps/mobile/src/features/owner/RevenueChart.tsx`, `apps/mobile/src/app/router.tsx` | AC-1 to AC-5, AC-9 to AC-13, AC-15, AC-16, AC-18 (AC-10 and AC-11 only financials and venues parts) |
| 2 | "Unpaid" section and "Paid" button (money path) | `packages/client/src/owner-revenue.ts`, `packages/client/src/owner-revenue.test.ts`, `apps/mobile/src/features/owner/UnpaidList.tsx`, `apps/mobile/src/features/owner/RevenueScreen.tsx`, `apps/mobile/src/features/owner/RevenueScreen.test.tsx` | AC-6, AC-7, AC-8, AC-17, and the bookings part of AC-10, AC-11, AC-12 |
| 3 | `verify-flow` flow and `PROGRESS.md` | `.agents/skills/verify-flow/references/flows/mobile-owner-revenue.md`, `.agents/skills/verify-flow/references/targets.md`, `.agents/skills/verify-flow/scripts/mobile-owner-revenue.mjs`, `.agents/skills/verify-flow/scripts/run.mjs`, `.agents/skills/verify-flow/SKILL.md`, `PROGRESS.md` | AC-14 |

`@map.md` is updated with `pnpm map` in each pull request. Step 3 follows the file list of F-025 step 3. The new flow runs in the `image` check without editing `ci.yml`.

## Edit boundaries

- May edit: the paths in the "Build order" table.
- Leave unchanged without approval: `apps/web/`, `apps/api/`, `packages/shared/`, `prisma/`, `apps/mobile/src/components/`, `apps/mobile/src/app/App.tsx`, `apps/mobile/src/features/owner/RequestsScreen.tsx`, `apps/mobile/src/features/owner/ScheduleScreen.tsx`, other features in `apps/mobile/src/features/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Money: app displays revenue different from server number | Step 2 | App only displays `revenue` and numbers from the API. App does not sum `priceTotal` itself. After marking paid, the app reloads the API (AC-7, AC-8) |
| Money: tapping "Paid" by mistake or twice | Step 2 | Button locks while waiting, one PATCH per row (AC-7). Server checks `CONFIRMED` status and owner permission (F-015, BR-23). This step has no unmark button: see open question 1 |
| Personal data: customer names in "Unpaid" | Steps 2 and 3 | API only returns bookings at the owner's courts (BR-23). Live screenshots mask names and phone numbers (AC-14, BR-20). App does not store them in `localStorage` |
| Timezone: week and month periods shift dates when CI runs in UTC | Step 1 | Tests use a clock with offset and the boundary date `2026-03-31` (AC-15, BR-27) |
| Live flow marks real booking as paid | Step 3 | Flow is read-only. No PATCH on live (AC-14) |

No changes to server code or schema. The payment collection flow already had `rule-review` in F-015. No need for another `rule-review`. A Reviewer in a fresh session still reviews step 2, because this step touches money.

## Assumptions

1. A week runs from Monday to Sunday, as in F-015.
2. Defaults to opening "Week" of today, first venue by name. Reason: web does the same (`FinancialDashboard`).
3. The "Unpaid" section fetches from `GET /api/owner/bookings?status=CONFIRMED` and filters on the app side. Reason: no API change, and an owner's booking count is still small (same approach as F-025).
4. The "Unpaid" section includes upcoming bookings in the period. Reason: an owner can collect payment before the play time, and the API calculates `unpaidBookings` the same way.
5. No unmark button on the app. Owners fix mistakes on web. Reason: keep the brief within 3 pull requests.
6. The heatmap belongs to web and has no API yet. The app does not show it.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Does the owner need a button to unmark "Paid" on the app? Default: no | Project owner | Nothing |
| Does the owner need an arbitrary date picker besides "Previous period" and "Next period"? Default: no | Project owner | Nothing |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The flow `mobile-owner-revenue` runs in the `image` check.
- A Reviewer in a fresh session has reviewed step 2.
