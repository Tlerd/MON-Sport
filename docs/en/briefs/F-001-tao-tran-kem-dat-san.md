---
style: ste80
lang: en
---

# F-001: Create match with court booking, block overlapping time slots

Status: superseded. For reference only, do not code from this file (ADR 0002).
Source: `docs/en/spec/dac-ta-ky-thuat.md` §4.1, §5, §6 (M2), §9 criteria 1, 2, 6. Written with skill `feature-brief` on 16/10/2026.

## Decisions

You finalized these items on 16/10/2026.

| # | Decision | Consequence |
|---|---|---|
| 1 | Copy §3–§6 and §9 of spec `9.` into `docs/en/spec/` of the repo. The repo is the source of truth for technical details | Record as ADR 0001. Update the Specification section of `AGENTS.md` |
| 2 | D2: separate the `Booking` table right in F-001 | `EXCLUDE` is on `Booking`. `Match` points to `Booking` |
| 3 | Use Prisma 7.10.1 | Recheck error code `23P01` and the Supabase migration URL configuration on version 7 |
| 4 | Court and time live only in `Booking` | `Match` does not have `courtId`, `startAt`, `endAt` |

## Goal

A Host can create a match on a court in a time slot. The system rejects any time slot that overlaps an active booking on that same court.

## Non-goals

| Non-goal | Reason | When to do |
|---|---|---|
| Real login with Zalo | Spec keeps mock `AuthProvider` until v0.3 (D10) | v0.3 |
| `HOLD` status and hold expiration | M2 only has `CONFIRMED` (§4.1) | v0.3 |
| Join match, leave match, `FULL` | Belongs to M3 | F-002 |
| Payment, VietQR | Prohibited until the end of Phase 0 | v0.3 |
| Availability schedule and direct court booking | Venue owners have not entered schedules yet | v0.4 |
| Flutter app | App starts in v0.3 | v0.3 |
| Admin screen to enter courts | Use seed data for this slice | Separate brief for M2 |

## Acceptance criteria

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Court `C1` is free from 19:00 to 20:00 on 20/11/2026 | 50 parallel requests create a match on `C1`, 19:00–20:00 | Exactly 1 request receives 201. 49 requests receive 409 "This time slot was just booked" |
| AC-2a | `C1` has a booking for 19:00–20:00 | Host creates a match on `C1`, 20:00–21:00 | 201. Two adjacent time slots coexist |
| AC-2b | `C1` has a booking for 19:00–20:00 | Host creates a match on `C2`, 19:00–20:00 | 201 |
| AC-2c | Booking for 19:00–20:00 on `C1` is `CANCELLED` | Host creates a match on `C1`, 19:00–20:00 | 201 |
| AC-6 | Match has `startAt` = 2026-11-20T12:00:00Z | Web displays the match | Web shows 19:00 on 20/11/2026 (`Asia/Ho_Chi_Minh`) |

## Contract

Zod in `packages/shared` is the single source of truth for the API contract.

| Endpoint | Change | Request | Response and errors |
|---|---|---|---|
| `POST /api/matches` | new | `courtId`, `startAt`, `endAt` (for `Booking`). `sport`, `capacity`, `pricePerSlot`, `minLevel`, `maxLevel` (for `Match`). `confirmedWithOwner: true` | 201 match with `booking`. 409 overlapping time slot. 400 invalid data |
| `GET /api/matches/:id` | new | `id` | 200 match, with court and time from `booking`. 404 |

## Data

| Table | Change | Migration step |
|---|---|---|
| all `DateTime` | `@db.Timestamptz(3)` | expand: repo is empty, so create fresh |
| `Venue`, `Court` | `Court.sports Sport[]` | create new |
| `Booking` | courtId, startAt, endAt, status, source, createdById, priceTotal. `CHECK ("endAt" > "startAt")`. `EXCLUDE USING gist` on court and time range, only for `HOLD` and `CONFIRMED` | hand-written migration using `prisma migrate dev --create-only`, with `btree_gist` |
| `Match` | `hostId`, `sport`, `capacity`, `pricePerSlot` (display only), `minLevel`, `maxLevel`, `status` `OPEN/FULL/CANCELLED/FINISHED`, `bookingId` unique, `joinedCount` default 0. No court or time columns | create new |

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 0 | Project scaffold (if missing): NestJS, React, `packages/shared`, Postgres in CI | `apps/`, `packages/`, `.github/workflows/` | `pnpm check` runs |
| 1 | Contract and schema | `packages/shared/src/`, `apps/api/prisma/` | Zod schema tests. Migration runs on real Postgres |
| 2 | Server | `apps/api/src/modules/matches/`, `apps/api/src/modules/bookings/` | AC-1, AC-2a, AC-2b, AC-2c |
| 3 | Screen | `apps/web/src/features/matches/` | AC-6 |

## Edit boundaries

- Allowed to edit: paths in the Build order table.
- Keep unchanged unless approved: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, already-run migrations.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: two overlapping bookings | `EXCLUDE` migration | AC-1 runs on real Postgres. Review in a fresh session before merge |
| Schema | PR 1 | Review in a fresh session (`AGENTS.md`, spec §8.3) |
| Prisma 7 reports code `23P01` differently than expected | error filter | Write a test for this error code first (§4.1) |
| Prisma 7 configures migration URL differently from version 6 | Supabase connection | Read Prisma 7 docs before PR 1, record the approach in an ADR |
| Supabase does not have `btree_gist` enabled yet | live environment | Check when creating the project |

## Open questions

No open questions block any AC.

## Done when

- Each AC has a passing test, with the test name starting with its label.
- `pnpm check` passes on the final PR.
- A fresh session has reviewed PR 1 and PR 2.
