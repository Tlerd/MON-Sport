---
style: ste80
lang: en
---

# F-031: Venue owner staff accounts

Status: draft
Source: `docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md` (section W3, UC-17). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. User on 12/11/2026: code all V2 features, use agy 3.8 swarm, do not ask again.

## Goal

A venue owner creates a staff account for one of their venues. Staff log in with phone number and password. Staff view "Court schedule" and "Requests" for that venue. Staff confirm or reject booking requests, and enter phone bookings (including recurring bookings from F-030). Staff do not view revenue, edit prices, or cancel bookings. Verify with API tests and web screen tests.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Staff cancel bookings or mark them as paid | Intake W3 leaves this open. Cancellation and money belong to the venue owner. Defaulting to the safer option | When you finalize row 59 of `HUMAN_DECISIONS.md` |
| One staff member works for multiple venues | Needs a join table and venue selection | When you need it |
| Notifications for staff | `BOOKING_REQUESTED` notifications still go to the venue owner | When you need it |
| Mobile app for staff | Build web first. App routes `STAFF` to a "Use web" notice | W3 app brief |
| Staff change their own password | No password change flow yet | Later brief |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

- AC-1: `Role` adds `STAFF`. `CreateStaffRequest` accepts `name`, `phone`, `password`, and `consent` as `true`, like `CreateOwnerRequest`. Weak passwords or passwords containing the phone number are rejected (BR-31). `StaffView` has `id`, `name`, `phone`, `venueId`, `lockedAt`.
- AC-2: `POST /api/owner/venues/:venueId/staff` by the venue owner who owns the venue creates a `User` with role `STAFF`, `staffVenueId` = `venueId`, `consentAt` = creation time, and hashed password. Returns 201 with `StaffView`. A phone number that already has an account returns 409 "This number already has an account".
- AC-3: A venue owner who does not own the venue receives 404 when creating, viewing, or locking staff of that venue (BR-23). `USER`, `ADMIN`, and `STAFF` receive 403.
- AC-4: `GET /api/owner/venues/:venueId/staff` returns the venue's staff, sorted by name. `POST /api/owner/staff/:id/lock` locks the account (`lockedAt`) and revokes old sessions (`sessionsValidFrom`, BR-32). Locked staff cannot log in, with the existing lock message.
- AC-5: Staff log in via `POST /api/auth/login`. The session has `role` = `STAFF`.
- AC-6: Staff calling `GET /api/owner/venues` receive exactly one venue: their own venue. `GET /api/owner/bookings` returns only bookings for courts belonging to that venue.
- AC-7: Staff confirm and reject requests for their own venue (UC-4), with the same locks and rules as the venue owner (BR-6, BR-7, BR-8). Requests for another venue return 403, as with a venue owner.
- AC-8: Staff enter phone bookings (`POST /api/owner/bookings`) and recurring bookings (`POST /api/owner/bookings/recurring`) on courts of their own venue. Courts of another venue return the same error as a venue owner who does not own the court.
- AC-9: Staff receive 403 on the following actions:
  - cancel a booking and mark it as paid.
  - edit a venue, edit a court, and edit prices.
  - financial reports.
  - create and lock staff.
- AC-10: The migration only adds the `STAFF` value to `Role` and the `User.staffVenueId` column (nullable, foreign key to `Venue`). Existing users do not change. Admin stats (`stats.service.ts`) count `STAFF` accounts separately and still type-check.
- AC-13: When admin changes the owner of a venue, all staff of that venue are locked and lose old sessions in the same transaction. When admin locks a venue owner, all staff of that venue owner's venues are also locked and lose old sessions.
- AC-14: `PRIVACY_NOTICE` states that venue staff see the name and phone number of customers booking courts at that venue (BR-55 extends BR-20).
- AC-11: Web: the venue owner's "My venues" page has a "Staff" section for each venue. This section has:
  - a staff list with name, phone number, and status.
  - an "Add staff" form with name, phone number, password, and a consent checkbox "The staff member agreed to the personal data notice".
  - a "Lock" button with a confirmation dialog.
- AC-12: Web: logged-in staff see the venue owner shell with only "Court schedule" and "Requests". There is no "Revenue", "My venues", or cancel and collect-payment buttons on those screens. Opening the revenue URL directly redirects to "Court schedule".

## Contract

`packages/shared/src/account.ts` (or the file containing `Role`):

```ts
// Role: thêm 'STAFF'.
// The shape of CreateOwnerRequest: BR-31 needs the phone, so the weak-password check is object-level.
export const CreateStaffRequest = z
  .object({ name: Name, phone: Phone, password: Password, consent: z.literal(true, { error: Messages.consent }) })
  .strict()
  .superRefine(notWeak);
export type CreateStaffRequest = z.infer<typeof CreateStaffRequest>;

export const StaffView = z.object({
  id: z.uuid(),
  name: z.string(),
  phone: Phone,
  venueId: z.uuid(),
  lockedAt: Instant.nullable(),
});
export type StaffView = z.infer<typeof StaffView>;
export const STAFF_PHONE_TAKEN = 'Số này đã có tài khoản';
```

New routes (role `OWNER`):

- `POST /api/owner/venues/:venueId/staff` → 201 `StaffView`.
- `GET /api/owner/venues/:venueId/staff` → `StaffView[]`.
- `POST /api/owner/staff/:id/lock` → 200 `StaffView`.

Routes changing role from `OWNER` to `OWNER` and `STAFF`: `GET /api/owner/venues`, `GET /api/owner/bookings`, `POST /api/owner/bookings/:id/confirm`, `POST /api/owner/bookings/:id/reject`, `POST /api/owner/bookings`, `POST /api/owner/bookings/recurring`.

## Data

- New value `STAFF` on enum `Role`.
- New column `User.staffVenueId String? @db.Uuid`, foreign key to `Venue.id`, indexed. Only `STAFF` accounts have a value.
- Migration `20261112100000_f031_staff`. Additive only.
- Record in `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`. Add BR-55 to `business-rules.md` and UC-17 to `use-cases.md`.

## Lock order

No new locks. Every staff action uses the exact lock order of the corresponding venue owner action: `Venue` (FOR SHARE), then `Court` (FOR UPDATE). For staff, the condition after locking `Venue` is `venue.id = staffVenueId`, instead of `venue.ownerId = ownerId`. A single function builds the access scope from the caller: `{ ownerId }` for `OWNER`, `{ venueId }` for `STAFF`. `SessionGuard` adds `staffVenueId` to `AuthedRequest`. The `SessionUser` response does not change.

## Build order

One pull request for each row. Each pull request passes the check command on its own. Step 1 branches from step 2 of F-030 and uses that branch as base, because AC-8 needs the `/recurring` route.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract, schema, server | `packages/shared/src/`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/`, `apps/api/prisma/migration.test.ts`, `apps/api/src/modules/auth/`, `apps/api/src/modules/bookings/`, `apps/api/src/modules/venues/`, `apps/api/src/modules/staff/`, `apps/api/src/modules/finance/`, `apps/api/src/modules/admin/`, `apps/api/src/app.module.ts`, `apps/mobile/src/` (only what is needed for the new `Role`), `docs/en/requirements/`, `HUMAN_DECISIONS.md`, `PROGRESS.md`, `@map.md` | AC-1 to AC-10, AC-13, AC-14 |
| 2 | Screen | `apps/web/src/features/venues/`, `apps/web/src/features/staff/`, `apps/web/src/features/bookings/`, `apps/web/src/app/`, `apps/web/src/styles.css`, `@map.md` | AC-11, AC-12 |

## Edit boundaries

- May edit: the paths in "Build order", in their respective steps.
- Leave unchanged without approval: existing migrations, `DESIGN.md`, `REVIEW.md`, `apps/api/src/modules/matches/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Access control: staff view or edit another venue's data | Step 1 | One scope function for all actions. AC-6 to AC-9. Review with the strongest model and skill `rule-review` |
| Personal data: venue owner enters staff name and phone number. Staff see customer phone numbers | Step 1, 2 | Required consent checkbox (`consent`), `consentAt` saved at creation (BR-29). Do not display password. AC-13, AC-14 |
| Schema: add enum value and column | Step 1 | Additive only. AC-10 |
| Regression: venue owner screens and tests | Step 1, 2 | Existing venue owner tests must pass |

## Assumptions

| Assumption | Why |
|---|---|
| Staff do not cancel bookings or mark them as paid (row 59) | Intake W3 leaves booking deletion open. Cancellation and money affect customers and revenue, so choosing the safer default |
| Each staff member works for one venue | Enough for on-site court staff. A column on `User` is simpler than a join table |
| "Delete" staff means lock the account | Keeps the history of bookings that staff confirmed. Do not delete data |
| Venue owner confirms staff consent (BR-29) | Staff do not self-register |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Can staff cancel bookings and mark them as paid? Default: no | You | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
