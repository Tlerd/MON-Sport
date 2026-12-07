---
style: ste80
lang: en
---

# F-002: Submit booking request, venue owner confirms or rejects

Status: accepted
Source: `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-3, UC-4 and flow 1.1 (login) of UC-1. `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-1 to BR-9, BR-20, BR-22, BR-23, BR-25, BR-27. `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`. You handed over this brief on 16/10/2026.

## Goal

A user can submit a request to book a time slot on a court, and the venue owner can confirm or reject that request. The user checks the result by the status of the booking on the screen.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Account registration (UC-1, flow 1.0) | This slice uses accounts in the seed. Only implements login flow 1.1 | Next brief |
| Admin screen to create venues and courts (UC-10) | Seed replaces it, because the pilot only has 3 venues | Brief for UC-10 |
| Available time slot grid (UC-2) | Form selects the time directly. A time already booked returns error 409 | Brief for UC-2 |
| Request list with live updates (SSE) | Venue owner reloads the page to see new requests | Brief for UC-14 |
| Web Push and in-app notifications (UC-14) | Requires a separate push service | Brief for UC-14 |
| Cancel booking, phone-call customer booking, match (UC-5 to UC-9) | Each use case has its own brief | Later briefs |

## Acceptance criteria

Shared data: venue "Cầu lông A" opens 06:00–23:00, has "Sân 1" (normal hours 80,000 VND/hour, peak hours 120,000 VND/hour) and "Sân 2". Play date is 20/11/2026. All times are in `Asia/Ho_Chi_Minh`. User "An" (`0901234567`) and venue owner "Bình" (`0912345678`) are in the seed.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | "Sân 1" is available 20:00–21:00 | 50 users submit a request for 20:00–21:00 on "Sân 1" at the same time | Exactly 1 request receives 201. 49 requests receive 409 "Khung giờ này vừa có người đặt" |
| AC-2 | "Sân 1" has a "Pending" booking 19:00–20:00 | An submits a request for 20:00–21:00 on "Sân 1" | 201. Both adjacent bookings exist together |
| AC-3 | "Sân 1" has a "Rejected" booking 19:00–20:00 | An submits a request for 19:00–20:00 on "Sân 1" | 201 |
| AC-4 | "Sân 1" is available | An submits a request for 16:30–18:00 | 201, `priceTotal` = 160,000 (40,000 + 60,000 + 60,000) |
| AC-5 | "Sân 1" is available | An submits a request for 21:30–22:30 | 201, `priceTotal` = 100,000. The 22:00–22:30 interval is charged at normal hours |
| AC-6 | "Sân 1" is available | An submits a request for 19:15–20:15 | 400 "Giờ phải theo bước 30 phút" |
| AC-7 | "Sân 1" is available | An submits a request for 19:00–19:30 | 400 "Mỗi booking dài ít nhất 1 giờ" |
| AC-8 | "Sân 1" is available, current time is 20/11/2026 10:00 | An submits a request for 20:00–21:00 | `confirmDeadline` = 20/11/2026 12:00 |
| AC-9 | "Sân 1" is available, current time is 20/11/2026 18:30 | An submits a request for 20:00–21:00 | `confirmDeadline` = 20/11/2026 19:00 |
| AC-10 | "Sân 1" is available, current time is 20/11/2026 19:10 | An submits a request for 20:00–21:00 | 400 "Đã quá hạn đặt trong app. Hãy gọi chủ sân" |
| AC-11 | "Sân 1" is available | An submits a request for 05:00–06:00 | 400 "Ngoài giờ mở cửa" |
| AC-12 | An's booking 20:00–21:00 is "Pending", current time is 11:00 | Bình confirms that booking | 200, `status` = `CONFIRMED`, `confirmedAt` = 11:00 |
| AC-13 | An's booking 20:00–21:00 is "Pending" | Bình rejects that booking | 200, `status` = `REJECTED` |
| AC-14 | An's booking 20:00–21:00 was created at 10:00, not confirmed yet, current time is 12:01 | User "Chi" submits a request for 20:00–21:00 on "Sân 1" | 201. An's booking has `status` = `EXPIRED` |
| AC-15 | An's booking was created at 10:00, current time is 12:01 | Bình confirms that booking | 409 "Yêu cầu đã hết hạn" |
| AC-16 | An's booking on "Cầu lông A" is "Pending" | Venue owner "Dũng" of another venue confirms that booking | 403 |
| AC-17 | An's booking is "Pending" | Admin confirms that booking | 403 |
| AC-18 | Bình opens the request list | The system returns the "Pending" bookings | Each booking includes An's name and phone number `0901234567` |
| AC-19 | An has an account in the seed | An logs in with `0901234567` and a wrong password | 401 "Sai số điện thoại hoặc mật khẩu" |
| AC-20 | An is logged in on the web | An selects "Sân 1", 16:30–18:00 on 20/11/2026 and clicks "Gửi yêu cầu" | The screen shows "Chờ xác nhận" and "160.000đ" |
| AC-21 | Bình is logged in, has An's request | Bình clicks "Xác nhận" on An's row | That row shows "Đã xác nhận" |

## Contract

Zod in `packages/shared/src/` is the single source. The price calculation function (BR-5) and the confirmation deadline calculation function (BR-7) are pure functions in `packages/shared`.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `POST /api/auth/login` | new | `phone`, `password` | 200 `{ id, name, role }` and httpOnly cookie `session` · 401 |
| `POST /api/auth/logout` | new | — | 204, clears cookie |
| `GET /api/auth/me` | new | cookie | 200 `{ id, name, role }` · 401 |
| `GET /api/venues` | new | — | 200 list of venues: `id`, `name`, `address`, `phone`, `opensAt`, `closesAt`, `courts[]` (`id`, `name`, `sport`, `priceNormal`, `pricePeak`) |
| `POST /api/bookings` | new | `courtId`, `startAt`, `endAt` (ISO 8601). Role `USER` | 201 booking · 400 Vietnamese errors in AC-6, AC-7, AC-10, AC-11 · 401 · 409 "Khung giờ này vừa có người đặt" |
| `GET /api/bookings/mine` | new | cookie | 200 bookings of the caller, newest first |
| `GET /api/owner/bookings` | new | `status` (default `PENDING`). Role `OWNER` | 200 bookings of the caller's venues, with `customer` (`name`, `phone`) |
| `POST /api/owner/bookings/:id/confirm` | new | — | 200 booking · 403 · 404 · 409 "Yêu cầu đã hết hạn" or "Yêu cầu không còn chờ xác nhận" |
| `POST /api/owner/bookings/:id/reject` | new | — | Same as `confirm` |

Returned booking includes: `id`, `courtId`, `startAt`, `endAt`, `status`, `source`, `priceTotal`, `confirmDeadline`, `confirmedAt`, `createdAt`.

## Data

| Table | Change | Migration step |
|---|---|---|
| `User` | new: `id`, `name`, `phone` (unique), `passwordHash`, `role`, `lockedAt`, `deletedAt`, `createdAt` | expand |
| `Venue` | new: `id`, `ownerId`, `name`, `address`, `phone`, `opensAt`, `closesAt` | expand |
| `Court` | new: `id`, `venueId`, `name`, `sport`, `priceNormal`, `pricePeak`. Unique (`venueId`, `name`) | expand |
| `Booking` | new: all fields from the data dictionary. `CHECK ("endAt" > "startAt")`. `EXCLUDE USING gist ("courtId" WITH =, tstzrange("startAt","endAt",'[)') WITH &&) WHERE ("status" IN ('PENDING','CONFIRMED'))` | expand. Hand-written migration using `prisma migrate dev --create-only`, with `CREATE EXTENSION IF NOT EXISTS btree_gist` |
| enum `Role`, `Sport`, `BookingStatus`, `BookingSource` | new, values per data dictionary | expand |
| Seed `apps/api/prisma/seed.ts` | 1 admin, 3 venue owners, 3 venues (1 football venue, 2 badminton venues), 2 courts each, users An and Chi | — |

Expiration (BR-8) needs no background job. Inside the booking creation transaction, the server transitions overdue `PENDING` bookings **for that exact court** to `EXPIRED`, then inserts. `GET /api/owner/bookings` and `confirm`, `reject` also transition overdue bookings before reading. The server gets the current time from a `Clock` provider, so tests can set the time.

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract and schema: Zod, price function, confirmation deadline function, Prisma 7.10.1, migration, seed | `packages/shared/src/`, `apps/api/prisma/`, `apps/api/prisma.config.ts`, `apps/api/package.json` | Zod tests. Price function tests for AC-4, AC-5. Deadline function tests for AC-8, AC-9. Migration runs on real Postgres |
| 2 | Server: login, `GET /api/venues`, user bookings and venue owner bookings | `apps/api/src/modules/auth/`, `apps/api/src/modules/venues/`, `apps/api/src/modules/bookings/`, `apps/api/src/app.module.ts` | AC-1 to AC-3, AC-6, AC-7, AC-10 to AC-19 |
| 3 | Screens: login, submit request form, my bookings, venue owner request list | `apps/web/src/features/auth/`, `apps/web/src/features/bookings/`, `apps/web/src/app/` | AC-20, AC-21 |

If PR 2 exceeds about 400 changed lines, split it into 2a (login, venues) and 2b (bookings).

## Edit boundaries

- May edit: paths in the Build order table, `apps/web/package.json`, `pnpm-lock.yaml`, `PROGRESS.md`.
- Leave unchanged without approval: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, `apps/api/src/modules/health/`, merged migrations.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: overlapping bookings | migration `EXCLUDE`, `POST /api/bookings` | AC-1 runs on real Postgres. Review in a fresh session before merging PR 1 and PR 2 |
| Prisma 7 reports error `23P01` differently than expected | error filter in PR 2 | Write a test for this error code first |
| Prisma 7 needs driver adapter and `prisma.config.ts` | PR 1 | Read Prisma 7 docs before coding. Use `@prisma/adapter-pg` 7.10.1 |
| Schema | PR 1 | Review in a fresh session |
| Personal data: venue owner sees phone number | AC-18 | Only the venue owner of that venue sees it (BR-20, BR-23). Review in a fresh session |
| Password and session security | PR 2 | Hash with argon2 using `@node-rs/argon2` (new dependency). Cookie httpOnly, `SameSite=Lax`, signed with `SESSION_SECRET`. Review in a fresh session |
| Expiration without a background job | PR 2 | An overdue `PENDING` booking still holds the time slot in the DB until the next read or write on that court. AC-14 tests this |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| How long does a login session last? Decided on 16/10/2026: 30 days | You | no |
| Actual court count for each venue (open item 1 of intake). Seed temporarily uses 2 courts per venue | You | no |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
