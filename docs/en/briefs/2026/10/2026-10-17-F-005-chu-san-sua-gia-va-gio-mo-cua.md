---
style: ste80
lang: en
---

# F-005: Venue owner edits prices and opening hours

Status: accepted (review round 2, pull request #34)
Source: intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`: UC-11, Permissions section ("Sửa giá và giờ mở cửa": venue owner for their own venue only), Hours and prices grid section, Acceptance UC-11, Assumptions (launch order UC-1, UC-10, UC-11). `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-11 (11.0, 11.0.E1, Assumptions). `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-4, BR-5, BR-6, BR-23, BR-25. `PROGRESS.md`, Next step 1.

## Goal

A venue owner can edit the normal-hour price and peak-hour price of each court, and the opening hours of their own venue, without an admin. Verify with the intake example: Bình changes the peak-hour price of "Sân 1" from 120.000đ to 150.000đ. New bookings use the new price. Existing bookings keep the old price.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Venue owner edits the venue name, address, or phone number, or edits a court name, sport, or adds a court | Intake, Permissions section: only admin can "Tạo và sửa đơn vị và sân" | When you change the Permissions table |
| Different opening hours by day of the week, days off, or public holidays | Data dictionary: one shared opening time and one shared closing time for all days | When a pilot venue needs it |
| Prices by day or changing the peak-hour window (17:00–22:00) | BR-4 fixes the peak-hour window. Intake has only 2 price levels | When you change BR-4 |
| Scheduling a future effective date for a new price | UC-11 only requires "new bookings use the new price". A new price takes effect immediately | When requested |
| Price change history | Bookings already store `priceTotal` (BR-6). UC-12 calculates revenue from bookings, not from court prices | When we need to audit who changed a price |
| Canceling or notifying users who have bookings outside the new opening hours | UC-11, Assumptions: new opening hours do not cancel existing bookings | When UC-14 (notifications) exists and you want to notify them |
| Changing the admin routes (`PATCH /api/admin/venues/:id`, `PATCH /api/admin/courts/:id`) | Admin can already edit prices and hours since F-003 | — |

## Acceptance criteria

Shared data: each test recreates this data before running, like `apps/api/src/modules/admin/venues.e2e.test.ts`. Admin (`0900000000`). Venue owner "Bình" (`0912345678`) manages "Cầu lông A": opens 06:00 (`opensAt` = 360), closes 23:00 (`closesAt` = 1380), has "Sân 1" and "Sân 2", badminton, 80.000đ normal hours and 120.000đ peak hours.

Venue owner "Dũng" (`0912345679`) manages "Cầu lông B" with "Sân 1" (80.000đ and 120.000đ). User "An" (`0901234567`). Current time is 17/10/2026 10:00 `Asia/Ho_Chi_Minh`. The booking date is 20/11/2026.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Bình is logged in | Bình calls `PATCH /api/owner/courts/<Sân 1 of Cầu lông A>` with `{ pricePeak: 150000 }` | 200 and `{ id, name: "Sân 1", sport: "BADMINTON", priceNormal: 80000, pricePeak: 150000 }`. `GET /api/venues` shows the new price for "Sân 1" and the old price for "Sân 2" |
| AC-2 | An has a "Chờ xác nhận" booking for 20:00–21:00 on "Sân 1", `priceTotal` = 120000. An created this booking before Bình changed the price | Bình changes `pricePeak` to 150000. Then An sends a booking request for 21:00–22:00 on "Sân 1" | The old booking still has `priceTotal` = 120000. The new booking has `priceTotal` = 150000 (BR-6) |
| AC-3 | Bình is logged in | Bình calls `PATCH` on court "Sân 1" with `{ priceNormal: 90000, pricePeak: 150000 }`. Then An sends a booking request for 16:30–17:30 | 200. The new booking has `priceTotal` = 120000: 45.000đ for 16:30–17:00 and 75.000đ for 17:00–17:30 (BR-5) |
| AC-4 | A test transaction holds a row lock on `Court` for "Sân 1" (`SELECT ... FOR UPDATE`) | An sends a booking request for 20:00–21:00 on "Sân 1". The test reads `pg_locks` from another connection until there is an ungranted lock (`granted` = false), for up to 2 seconds. Then the test transaction changes `pricePeak` to 150000 and commits | The test sees the ungranted lock within 2 seconds. An's request receives 201 with `priceTotal` = 150000. With the code before F-005, this test receives 120000, because the server read the price before locking the court |
| AC-5 | Bình is logged in | Bình calls `PATCH /api/owner/venues/<Cầu lông A>` with `{ opensAt: 420, closesAt: 1320 }`. Then An sends a booking request for 06:00–07:00, then 21:00–22:00 | 200 and `VenueView` of "Cầu lông A" with `opensAt` = 420, `closesAt` = 1320, and 2 courts. The 06:00–07:00 request receives 400 "Ngoài giờ mở cửa". The 21:00–22:00 request receives 201 |
| AC-6 | An has a "Đã xác nhận" booking for 06:00–07:00 on "Sân 1", `priceTotal` = 80000 | Bình changes the opening hours to 07:00–22:00 | 200. The 06:00–07:00 booking remains "Đã xác nhận", `priceTotal` = 80000 (UC-11, Assumptions) |
| AC-7 | Bình is logged in | Bình sends `{ opensAt: 1320, closesAt: 1320 }`, then `{ closesAt: 300 }` | Each request receives 400 "Giờ đóng cửa phải sau giờ mở cửa" (11.0.E1). The second request compares the new `closesAt` with the stored `opensAt` (360). The venue remains 06:00–23:00 |
| AC-8 | Bình is logged in | Bình sends hours `{ opensAt: 375 }`, `{ closesAt: 1470 }`. Bình sends prices `{ pricePeak: 0 }`, `{ pricePeak: 10000001 }`, `{ pricePeak: 150000.5 }` | 400 with, in order, "Giờ phải theo bước 30 phút", "Giờ phải trong khoảng 00:00–24:00", "Giá phải lớn hơn 0", "Giá tối đa 10.000.000đ một giờ", "Dữ liệu không hợp lệ". No value changes |
| AC-9 | Bình is logged in | Bình sends to the venue `{ name: "Cầu lông Z" }`, `{ ownerId: <id of Dũng> }`, `{ opensAt: 420, phone: "0999999999" }`, and `{}`. Bình sends to the court `{ name: "Sân 9" }`, `{ sport: "FOOTBALL" }`, and `{}` | Each request receives 400 "Dữ liệu không hợp lệ". The venue and court do not change |
| AC-10 | Bình is logged in | Bình calls `PATCH` on "Cầu lông B" and on "Sân 1" of "Cầu lông B" with valid values. Bình calls `PATCH` on a non-existent UUID on each route. Bình calls `PATCH /api/owner/venues/abc` and `PATCH /api/owner/courts/abc` | Dũng's venue and the non-existent UUID receive 404 "Không tìm thấy đơn vị". Dũng's court and the non-existent court receive 404 "Không tìm thấy sân". `abc` receives 400 "Dữ liệu không hợp lệ". Dũng's data does not change (BR-23) |
| AC-11 | Admin transfers "Cầu lông A" to Dũng using `PATCH /api/admin/venues/:id` | Bình calls `PATCH` on "Cầu lông A" and on its "Sân 1". Dũng calls `PATCH` on "Sân 1" of "Cầu lông A" with `{ pricePeak: 150000 }` | Bình receives 404 on both routes. Dũng receives 200 |
| AC-12 | An and admin are logged in. Another request has no cookie | Each calls `PATCH /api/owner/venues/:id` and `PATCH /api/owner/courts/:id` of "Cầu lông A" | An 403, admin 403, no cookie 401, on each route. No value changes |
| AC-13 | Bình is logged in on the web, and the "Đơn vị của tôi" section shows "Cầu lông A" | Bình clicks "Sửa giờ mở cửa", selects 07:00 and 22:00, and clicks "Lưu" | Web calls `PATCH /api/owner/venues/<id>` with `{ opensAt: 420, closesAt: 1320 }`. The venue card shows "07:00–22:00" |
| AC-14 | Same as AC-13 | Bình clicks "Sửa giá" on "Sân 1", enters 150000 into the "Giá cao điểm" field, and clicks "Lưu" | Web calls `PATCH /api/owner/courts/<id>` with `{ priceNormal: 80000, pricePeak: 150000 }`. The "Sân 1" row shows "150.000đ" |
| AC-15 | Same as AC-13. The API returns 400 "Giờ đóng cửa phải sau giờ mở cửa" | Bình saves the opening hours | The form shows that error message with `role="alert"`. The venue card still shows "06:00–23:00" |

## Contract

Zod in `packages/shared/src/account.ts` is the single source. The error messages already exist in `Messages` from F-003.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `OwnerVenueUpdate` | new | `{ opensAt?, closesAt? }`, same rules as `VenueInput` (multiple of 30, `opensAt` 0–1410, `closesAt` 30–1440). Strict: any other key receives "Dữ liệu không hợp lệ". Must have at least one key | — |
| `OwnerCourtUpdate` | new | `{ priceNormal?, pricePeak? }`, same `Price` rules as `CourtInput`. Strict. Must have at least one key | — |
| `PATCH /api/owner/venues/:id` | new | `OwnerVenueUpdate` | 200 `VenueView`, courts sorted by name. 400 when Zod fails, or when the hours after merging with the stored values fail `VenueInput` (message "Giờ đóng cửa phải sau giờ mở cửa"). 401, 403 (not `OWNER`). 404 "Không tìm thấy đơn vị" when the venue does not exist or does not belong to the caller |
| `PATCH /api/owner/courts/:id` | new | `OwnerCourtUpdate` | 200 `CourtView`. 400, 401, 403 as above. 404 "Không tìm thấy sân" when the court does not exist or the court's venue does not belong to the caller |
| `POST /api/bookings` | changed | — | Contract unchanged. The server reads the court's prices and the venue's opening hours inside the transaction, after locking the `Court` row (AC-4) |

Order in `PATCH /api/owner/venues/:id`, inside one transaction:

1. Validate Zod `OwnerVenueUpdate`. Validate `:id` with `ParseUUIDPipe` like the admin route.
2. `SELECT ... FROM "Venue" WHERE id = $id FOR UPDATE`. No row, or `ownerId` differs from the caller: 404.
3. Merge the body into the stored row and validate with `VenueInput`. Invalid: 400.
4. Write only `opensAt` and `closesAt` present in the body. CHECK `Venue_hours_check` remains the final guard: its error maps to the hours message, like `isHoursViolation` of the admin route.

Order in `PATCH /api/owner/courts/:id`, inside one transaction:

1. Validate Zod `OwnerCourtUpdate` and `:id`.
2. Read `venueId` of the court. Not found: 404.
3. `SELECT ... FROM "Venue" WHERE id = $venueId FOR SHARE`. The admin route changes the venue owner using `FOR UPDATE`, so the old venue owner cannot write after the venue has been transferred to someone else. `ownerId` differs from the caller: 404.
4. Write only `priceNormal` and `pricePeak` present in the body. The `UPDATE` statement locks the `Court` row, so it queues with booking requests (AC-4).

In `BookingsService.request`: the transaction locks the `Court` row with `FOR UPDATE` as it does now, then re-reads the court and the venue inside that transaction. Pricing (BR-5) and the opening-hours check use the re-read data. Error messages and status codes do not change. Re-reading the opening hours does not block a concurrent hours-update command. See the risk row on opening hours.

## Data

| Table | Change | Migration step |
|---|---|---|
| — | No schema change. `Venue.opensAt`, `Venue.closesAt`, `Court.priceNormal`, `Court.pricePeak`, and the CHECK constraints already exist from F-002 and F-003 | — |
| `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md` | No change | — |

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract and API: `OwnerVenueUpdate`, `OwnerCourtUpdate`, the two venue owner `PATCH` routes, read prices after lock in `BookingsService.request`. This brief with Status: accepted | `packages/shared/src/account.ts`, `packages/shared/src/account.test.ts`, `apps/api/src/modules/venues/` (including new test file `owner-venues.e2e.test.ts`), `apps/api/src/modules/bookings/bookings.service.ts`, `PROGRESS.md`, this brief file. The venue owner route imports `isHoursViolation` from `apps/api/src/modules/admin/db-errors.ts` without changing that file | Zod tests for AC-8 and AC-9. AC-1 through AC-12 in `owner-venues.e2e.test.ts`. Existing tests in `bookings.e2e.test.ts` still pass |
| 2 | Screen: "Sửa giờ mở cửa" and "Sửa giá" forms in "Đơn vị của tôi". `PROGRESS.md` | `apps/web/src/features/venues/`, `apps/web/src/lib/format.ts` (add shared `HALF_HOURS`), `apps/web/src/features/admin/VenueAdmin.tsx` (change `HALF_HOURS` import only), `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-13 through AC-15 in `MyVenues.test.tsx`. Existing test AC-28 still passes |

The web form uses 30-minute step time selectors like the admin form: opening time 00:00–23:30, closing time 00:30–24:00. The price input is `input type="number"`, `min=1`, `step=1`. Each form has "Lưu" and "Hủy" buttons. After saving, the card uses the values from the response. Screens 390px wide remain usable.

The "Sửa giờ mở cửa" and "Sửa giá <court name>" buttons sit in one row below the card's court list. The card opens one form at a time. `CourtPrices` does not change, because the admin screen also uses it.

## Edit boundaries

- May edit: the paths in the Build order table, `pnpm-lock.yaml` when needed.
- Leave unchanged without approval: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, `apps/api/prisma/` (schema, migration, seed), `apps/api/src/modules/auth/`, `apps/api/src/modules/admin/venues.controller.ts`, `apps/api/src/modules/admin/accounts.controller.ts`, `apps/api/src/modules/admin/db-errors.ts`, `apps/api/src/modules/database/`, `apps/web/src/components/`, `apps/web/src/features/bookings/`, files in `docs/en/requirements/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Money: a booking request reads the old price while the venue owner changes the price | `BookingsService.request` | Read prices after locking the `Court` row. AC-4 runs on real Postgres. Review in a fresh session |
| Concurrency: admin transfers the venue to another venue owner while the old venue owner edits | The two venue owner `PATCH` routes | `FOR UPDATE` on `Venue` when editing hours, `FOR SHARE` when editing prices. Review in a fresh session to check this race. AC-11 only checks the result after transferring the venue |
| Permissions: venue owner edits another person's venue (BR-23) | The two `PATCH` routes | `ownerId` = caller condition inside the transaction. 404, does not reveal whether the venue exists. AC-10, AC-12 |
| Venue owner edits admin-only fields | Zod strict | AC-9 |
| A booking request runs concurrently with an opening-hours update | `BookingsService.request` | The request reads the hours inside the transaction, after locking the `Court` row. The hours-update command only locks the `Venue` row, so the two operations do not queue. Any request that reads the hours before the hours-update commits uses the old hours and is accepted. Accepted risk: that booking is like an existing booking created before the hours change, and is kept (UC-11, Assumptions) |
| Deadlock between routes | Lock order | Edit prices: `Venue` (`FOR SHARE`), then `Court` (`UPDATE`). Edit hours: `Venue` only. Admin route to edit venue: `Venue`, then `User` (`FOR SHARE`) when changing venue owner. Admin route to edit court: `Court` only. Booking request: `Court` only, reads `Venue` without a lock. No route locks `Court` and then locks `Venue`, so there is no wait cycle |
| Booking screen shows the old price | `apps/web/src/features/bookings/BookingForm.tsx` | The screen calculates the preview price from the loaded court list. After the venue owner changes a price, a user with the page open sees the old price until they reload. The server calculates `priceTotal` and returns it in the response, so the booking always stores the correct price. Accepted risk at the pilot stage |

## Assumptions

- A venue owner editing a venue or court they do not own receives 404, not 403. Reason: do not reveal which venues exist. The `decide` route from F-002 returns 403 for bookings, and stays unchanged.
- An admin calling a venue owner route receives 403. Admin already has separate routes from F-003, and those routes do not check `ownerId`.
- An empty body `{}` receives 400. Saving with no changes is a screen bug.
- A new price takes effect as soon as the write commits. The intake has no effective date.
- New opening hours do not change existing bookings, including bookings outside the new hours (UC-11, Assumptions). The venue owner calls the customer if needed.
- This slice adds no new business rule. BR-6 and BR-23 are enough.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Should we notify users who have bookings outside the new opening hours? | You, when building UC-14 | no |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
