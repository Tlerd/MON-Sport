---
style: ste80
lang: en
---

# F-003: Account registration, admin account and venue management

Status: accepted
Source: `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-1 (flow 1.0 registration) and UC-10. `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-20, BR-22, BR-23, BR-24, BR-28, and BR-29 (new). `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`. Intake, Acceptance section of UC-1 and UC-10, and open item 4. The previous session handed off this brief on 17/10/2026.

## Goal

Users self-register, and the admin can create owners, venues, and courts, and lock accounts. Verify by having a new owner log in: the owner sees only their own venues.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Verify phone number by OTP | The intake does not require it. OTP requires a paid SMS service | When fake accounts appear during the pilot |
| Log in with Google | Not in the intake yet. Requires OAuth setup on Google Cloud | Planned in brief F-004, as requested on 17/10/2026. Not coded yet |
| Owner edits prices and opening hours (UC-11) | Separate use case, per the intake launch order | Brief for UC-11 |
| Delete a venue or delete a court | Existing bookings point to the court. Deleting removes history | When requested |
| Change password, forgot password, delete account (BR-26) | Requires a separate verification flow | Before the 4th real venue |
| Owner agrees to the notice on first login | Legal basis for owner data is still open (Open questions) | When you answer that question |
| Limit registration and failed login attempts | Low pilot scale: 300 users. Needs shared counter storage across instances | Before the pilot date |
| Full-page dashboard (UC-13) | Separate use case | Brief for UC-13 |

## Acceptance criteria

Shared data: each test recreates this data before running. Admin (`0900000000`). Owner "Bình" (`0912345678`) manages "Cầu lông A": opens at 06:00 (`opensAt` = 360), closes at 23:00 (`closesAt` = 1380), has "Sân 1" and "Sân 2", badminton, 80.000đ and 120.000đ per hour. Owner "Dũng" (`0912345679`) manages "Cầu lông B". User "An" (`0901234567`). Current time is 17/10/2026 10:00 `Asia/Ho_Chi_Minh`.

Tests on the live service use names with the prefix `test-`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Number `0901112233` has no account | An unauthenticated user submits registration: name "Lan", number `0901112233`, password `matkhau123`, `consent` = `true` | 201 `{ id, name: "Lan", role: "USER" }` and cookie `session`. `User.consentAt` = 17/10/2026 10:00 |
| AC-2 | Lan has account `0901112233`, password `matkhau123`, created by registration | Lan logs in with `0901112233` and `matkhau123` | 200, `role` = `USER` |
| AC-3 | An has account `0901234567` | An unauthenticated user submits registration with number `0901234567` | 409 "Số điện thoại này đã có tài khoản" |
| AC-4 | Number `0901112233` has no account | 10 registration requests for the same number are sent at the same time | Exactly 1 request receives 201. 9 requests receive 409 "Số điện thoại này đã có tài khoản" |
| AC-5 | Number `0901112233` has no account | An unauthenticated user submits registration with `consent` = `false`, then submits again without `consent` | Each request receives 400 "Bạn cần đồng ý với thông báo bảo vệ dữ liệu cá nhân". No new account is created |
| AC-6 | Number `0901112233` has no account | An unauthenticated user submits registration with password `1234567` (7 characters) | 400 "Mật khẩu có ít nhất 8 ký tự" |
| AC-7 | Number `0912345681` has no account | Admin creates owner: name "Giang", number `0912345681`, password `matkhau123` | 201, `role` = `OWNER`, `lockedAt` = null. Giang can log in with that number and password |
| AC-8 | An has account `0901234567` | Admin creates owner with number `0901234567` | 409 "Số điện thoại này đã có tài khoản" |
| AC-9 | An is not locked | Admin locks An, then An logs in with the correct password | Lock returns 200 with `lockedAt` = 17/10/2026 10:00. Login returns 403 "Tài khoản đã bị khóa" |
| AC-10 | An is logged in and has cookie `session` | Admin locks An, then An calls `GET /api/auth/me` with the old cookie | 401 |
| AC-11 | An is locked | Admin unlocks An, then An logs in | Unlock returns 200 with `lockedAt` = null. Login returns 200 |
| AC-12 | Admin is logged in | Admin locks the admin account itself | 400 "Không khóa được tài khoản admin". Admin can still use their session |
| AC-13 | Bình and An are logged in. Another request has no cookie | Each calls `POST /api/admin/owners`, `GET /api/admin/owners`, `POST /api/admin/users/search`, `POST /api/admin/users/:id/lock`, `POST /api/admin/users/:id/unlock` | Bình receives 403, An receives 403, request without cookie receives 401, on each route. No account is locked |
| AC-14 | Admin is logged in | Admin opens `GET /api/admin/owners`, then searches `{ phone: "0901234567" }`, `{ phone: "0909999999" }`, and `{ phone: "09" }` | The owner list has Bình and Dũng, without An. Searching An's number returns exactly 1 account. Searching an unused number returns `[]`. Number `09` returns 400 "Số điện thoại có 10 chữ số và bắt đầu bằng 0". No response has `passwordHash` |
| AC-15 | Giang is an owner and has no venue | Admin creates venue "Cầu lông C": owner Giang, address "12 Lê Lợi", number `0912345681`, opens 06:00, closes 23:00. Then admin adds "Sân 1" and "Sân 2", badminton, 80.000đ and 120.000đ | 201 for the venue and for each court. `GET /api/venues` has "Cầu lông C" with 2 courts |
| AC-16 | Giang manages "Cầu lông C" with 2 courts | Giang calls `GET /api/owner/venues` | 200, only "Cầu lông C" with 2 courts. No "Cầu lông A" or "Cầu lông B" |
| AC-17 | Admin is logged in | Admin creates a venue with An's `ownerId` (role `USER`), then with an `ownerId` not in the DB | Each request receives 400 "Chủ sân không hợp lệ" |
| AC-18 | Admin is logged in | Admin creates a venue with `opensAt` = 1380, `closesAt` = 360 | 400 "Giờ đóng cửa phải sau giờ mở cửa" |
| AC-19 | "Cầu lông A" opens at 06:00 | Admin updates "Cầu lông A" with `{ closesAt: 300 }`, then with `{ ownerId: <id of An> }` | First receives 400 "Giờ đóng cửa phải sau giờ mở cửa". Next receives 400 "Chủ sân không hợp lệ". "Cầu lông A" is unchanged |
| AC-20 | "Cầu lông A" has "Sân 1" and "Sân 2" | Admin adds court named "Sân 1" to "Cầu lông A", then renames "Sân 2" to "Sân 1" | Each request receives 409 "Tên sân đã có trong đơn vị này" |
| AC-21 | "Sân 1" of "Cầu lông A" has peak price 120.000đ | Admin updates "Sân 1" with `{ pricePeak: 150000 }`, and updates "Cầu lông A" with `{ closesAt: 1320 }` | 200 for each update. `GET /api/venues` returns `pricePeak` = 150000 and `closesAt` = 1320 |
| AC-22 | Bình and An are logged in. Another request has no cookie | Each calls `GET` and `POST /api/admin/venues`, `PATCH /api/admin/venues/:id`, `POST /api/admin/venues/:id/courts`, `PATCH /api/admin/courts/:id`. An and admin call `GET /api/owner/venues` | On each admin route: Bình 403, An 403, no cookie 401. On `GET /api/owner/venues`: An 403, admin 403, no cookie 401 |
| AC-23 | Migration for F-003 has run | A SQL statement inserts a venue with `closesAt` = `opensAt`, then inserts a court with `priceNormal` = 0 | Each statement receives SQLSTATE `23514` |
| AC-24 | An unauthenticated user opens the web app | They click "Tạo tài khoản", enter name, number, and password, without ticking the consent checkbox | The "Tạo tài khoản" button is disabled. The screen shows each paragraph of `PRIVACY_NOTICE` |
| AC-25 | The screen in AC-24 | They tick the consent checkbox and click "Tạo tài khoản" | The screen shows the booking request form and the name "Lan" in the top bar |
| AC-26 | Admin is logged in on the web app | Admin creates owner "Giang", then creates venue "Cầu lông C" for Giang, then adds "Sân 1" | The venue list on the screen shows "Cầu lông C" with "Sân 1" |
| AC-27 | Admin is logged in on the web app | Admin searches number `0901234567` and clicks "Khóa" | An's row shows "Đã khóa" and the "Mở khóa" button |
| AC-28 | Bình is logged in on the web app | The owner screen finishes loading | The "Đơn vị của tôi" section shows "Cầu lông A", "Sân 1", and "Sân 2", each court with "80.000đ" and "120.000đ". No other venues appear |
| AC-29 | An has been locked since 16/10/2026 10:00 | Admin locks An again, then locks an id not in the DB | First receives 200 with `lockedAt` = 16/10/2026 10:00. Next receives 404 |
| AC-30 | Admin is logged in | Admin creates a venue with `opensAt` = 375, then adds a court with `priceNormal` = 0 to "Cầu lông A" | First receives 400 "Giờ phải theo bước 30 phút". Next receives 400 "Giá phải lớn hơn 0" |

## Contract

Zod in `packages/shared/src/` is the single source of truth. All `/api/admin/*` routes are for role `ADMIN` only. Route `/api/owner/venues` is for role `OWNER` only. No route puts a phone number in the URL.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `RegisterRequest` | new | `name` (1–100 characters, trimmed at both ends), `phone`, `password` (8–128 characters), `consent` (`true`) | — |
| `PRIVACY_NOTICE` | new | Vietnamese string constant, one paragraph per line: personal data protection notice shown on the registration screen | — |
| `POST /api/auth/register` | new | `RegisterRequest`. Server ignores the `role` field | 201 `{ id, name, role }` and cookie `session` like login · 400 · 409 |
| `CreateOwnerRequest` | new | `name`, `phone`, `password` (8–128 characters) | — |
| `AccountView` | new | — | `id`, `name`, `phone`, `role`, `lockedAt`, `createdAt` |
| `POST /api/admin/owners` | new | `CreateOwnerRequest` | 201 `AccountView` · 400 · 409 |
| `GET /api/admin/owners` | new | — | 200 `AccountView[]` with role `OWNER`, ordered by name |
| `POST /api/admin/users/search` | new | `{ phone }` | 200 `AccountView[]` with 0 or 1 element · 400 |
| `POST /api/admin/users/:id/lock` | new | — | 200 `AccountView`. Locking an already locked account returns 200 and keeps the old `lockedAt` · 400 "Không khóa được tài khoản admin" · 404 |
| `POST /api/admin/users/:id/unlock` | new | — | 200 `AccountView` · 404 |
| `VenueInput` | new | `ownerId`, `name`, `address`, `phone`, `opensAt`, `closesAt`, per data dictionary | — |
| `VenueUpdate` | new | Fields of `VenueInput`, all optional | — |
| `CourtInput` | new | `name`, `sport`, `priceNormal`, `pricePeak`, per data dictionary | — |
| `CourtUpdate` | new | `name`, `priceNormal`, `pricePeak`, all optional. `sport` cannot be changed | — |
| `AdminVenueView` | new | — | `VenueView` plus `owner` (`id`, `name`, `phone`) |
| `GET /api/admin/venues` | new | — | 200 `AdminVenueView[]`, ordered by name |
| `POST /api/admin/venues` | new | `VenueInput` | 201 `AdminVenueView` · 400 "Chủ sân không hợp lệ" or "Giờ đóng cửa phải sau giờ mở cửa" |
| `PATCH /api/admin/venues/:id` | new | `VenueUpdate` | 200 `AdminVenueView` · 400 · 404 |
| `POST /api/admin/venues/:id/courts` | new | `CourtInput` | 201 `CourtView` · 400 · 404 · 409 "Tên sân đã có trong đơn vị này" |
| `PATCH /api/admin/courts/:id` | new | `CourtUpdate` | 200 `CourtView` · 400 · 404 · 409 |
| `GET /api/owner/venues` | new | — | 200 `VenueView[]` of venues whose `ownerId` is the caller |

On `PATCH /api/admin/venues/:id`, the server merges the body with the stored venue. Then the server validates the result with `VenueInput` and checks that `ownerId` has role `OWNER`. The server saves nothing when a check fails.

Zod 400 errors return the Vietnamese sentence of the first error, in field order. Those sentences are the ones in AC-5, AC-6, AC-14, AC-18, and AC-30, plus the sentences for name, long password, time range, and max price in `Messages`. Other Zod errors return "Dữ liệu không hợp lệ". The service reads the DB and returns the remaining two 400 sentences: "Không khóa được tài khoản admin" and "Chủ sân không hợp lệ".

The service converts unique errors (`P2002`) on `User.phone` and on (`Court.venueId`, `Court.name`) to 409. When two venue updates run at the same time, the DB CHECK may block the second one with `23514`. The service converts this error to 400 "Giờ đóng cửa phải sau giờ mở cửa".

## Data

| Table | Change | Migration step |
|---|---|---|
| `User` | new: `consentAt` timestamptz(3), nullable. Time when the user agreed to the personal data protection notice on registration | expand. Nullable column, so existing accounts do not change |
| `Venue` | new: `CHECK ("opensAt" >= 0 AND "closesAt" <= 1440 AND "closesAt" > "opensAt" AND "opensAt" % 30 = 0 AND "closesAt" % 30 = 0)` | expand. Seed data and data on the live service already satisfy this |
| `Court` | new: `CHECK ("priceNormal" > 0 AND "pricePeak" > 0 AND "priceNormal" <= 10000000 AND "pricePeak" <= 10000000)` | expand. Hand-written in the same migration |
| `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md` | add row `User.consentAt`, add `consentAt` to the fields of `User` | — |
| `docs/en/requirements/2026/10/2026-10-16-business-rules.md` | add BR-29: a self-registering user must agree to the personal data protection notice. Source: assumption for intake open item 4 | — |

No new tables.

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract and schema: Zod for F-003, `PRIVACY_NOTICE`, `consentAt` column, CHECK on `Venue` and `Court`, BR-29, data dictionary | `packages/shared/src/`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/` (new folder), `apps/api/prisma/migration.test.ts`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, this brief file | Zod tests for AC-5, AC-6, AC-18. AC-23 on real Postgres |
| 2 | Server: registration, owner accounts, lock and unlock | `apps/api/src/modules/auth/`, `apps/api/src/modules/admin/` (new), `apps/api/src/app.module.ts` | AC-1 to AC-14, AC-29 |
| 3 | Server: admin creates and updates venues and courts, owner's venues | `apps/api/src/modules/admin/`, `apps/api/src/modules/venues/` | AC-15 to AC-22, AC-30 |
| 4 | Screens: registration, admin screen, "Đơn vị của tôi" section | `apps/web/src/features/auth/`, `apps/web/src/features/admin/` (new), `apps/web/src/features/venues/` (new), `apps/web/src/app/`, `apps/web/src/components/`, `apps/web/src/lib/` | AC-24 to AC-28 |

If PR 4 exceeds about 400 changed lines, split into 4a (registration, my venues) and 4b (admin screen).

## Edit boundaries

- May edit: the paths in the Build order table, `apps/api/package.json`, `apps/web/package.json`, `pnpm-lock.yaml`, `PROGRESS.md`.
- Leave unchanged without approval: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, `apps/api/src/setup-app.ts`, `apps/api/src/modules/health/`, `apps/api/src/modules/bookings/`, `apps/api/src/modules/database/`, merged migrations.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Schema: new column on `User`, new CHECK on `Venue` and `Court` | PR 1 | Nullable column. CHECK runs on existing data. AC-23 runs on real Postgres. Review in a fresh session |
| Partial update breaks venue constraints | `PATCH /api/admin/venues/:id` | Server merges then validates with `VenueInput`. DB CHECK is the final guard. AC-19 tests this |
| Concurrency: two registrations with the same number, two courts with the same name | `POST /api/auth/register`, `POST /api/admin/owners`, court routes | Unique constraint in DB decides. `P2002` becomes 409. AC-4 runs on real Postgres. Review in a fresh session |
| Personal data: admin sees phone numbers | `GET /api/admin/owners`, `POST /api/admin/users/search` | Admin only views the owner list. Admin searches a user by exact number, not browsing a user list (BR-20). Phone number is in the body, not in the URL, so it does not enter Cloud Run request logs. Review in a fresh session |
| Personal data: consent on registration (Law 91/2025) | PR 1, PR 2, PR 4 | Required consent checkbox, notice shown on the registration screen, server saves `consentAt` (BR-29). Review in a fresh session |
| Personal data: changing a venue's owner | `PATCH /api/admin/venues/:id` | The new owner sees phone numbers in the venue's bookings (BR-20). The previous owner loses that access immediately |
| Security: privilege escalation via admin routes | PR 2, PR 3 | `@Roles('ADMIN')` on the whole controller. AC-13 and AC-22 test every route with owner, user, and cookie-less requests. Review in a fresh session |
| Security: password exposure | PR 2 | Argon2 hash like login. `AccountView` has no `passwordHash`. AC-14 tests this |
| Security: admin knows the owner's initial password | UC-10 step 1 | Admin sets a separate password for each owner and sends it via a private channel. Owner changes password when the change-password brief is done |
| Security: enumerating registered numbers, guessing passwords, and exhausting RAM with argon2 | `POST /api/auth/register`, `POST /api/auth/login` | The intake requires returning "số đã có tài khoản", so number enumeration is an accepted risk. Each argon2 hash uses about 19 MB RAM. No attempt limit yet. `PROGRESS.md` records this as a required step before the pilot date (open decision 2) |
| Venue of a locked owner | `GET /api/venues` | The venue still receives requests, but no one confirms them, so requests expire. Admin transfers the venue to another owner |
| Changing opening hours when bookings exist outside the new hours | PR 3 | Existing bookings stay unchanged. New hours apply only to new requests |

## Assumptions

- Open item 4 of the intake (Law 91/2025) has no answer yet. Safer choice: required consent checkbox and personal data protection notice on the registration screen. The server saves the consent time in `User.consentAt`. You and the legal advisor will edit the notice text later.
- Only self-registering users have `consentAt`. Accounts created by admin and seed accounts have `consentAt` = null.
- Passwords are 8–128 characters long. The intake does not state a length. This is a product decision for mobile users. NIST SP 800-63B-4 requires 15 characters for single-factor passwords, so you can raise this later.
- The server does not yet check passwords against common or breached password lists. This returns together with the attempt limit.
- Registration logs the user in immediately (UC-1, step 3). Cookie and session duration match login: 30 days.
- Admin does not browse a user list, because BR-20 only lets the booking's venue owner and the host see a user's phone number. Admin searches one account by exact phone number to lock it.
- Admin cannot lock an admin account. This prevents an admin from locking themselves out and losing access to the site.
- Admin can unlock an account, because an accidental lock must be fixable. The intake only mentions locking.
- Account lock takes effect immediately, because the guard reads `lockedAt` on every request. Old sessions of a locked account receive 401.
- Admin can update court prices in this slice, because UC-10 lets admin update courts. Existing bookings keep the old price (BR-6), because `priceTotal` was saved at booking time.
- Admin cannot change a court's sport, because future matches must share the court's sport (data dictionary, `Match.sport`). A body with `sport` receives 400.
- Maximum court price is 10.000.000đ per hour, error message "Giá tối đa 10.000.000đ một giờ". This limit keeps the booking total within the int4 column `Booking.priceTotal`.
- Times outside 00:00–24:00 receive "Giờ phải trong khoảng 00:00–24:00".
- The personal data protection notice has no version number yet. When the content changes, a later brief adds versioning.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Does Law 91/2025 require anything besides the consent checkbox and notice (intake open item 4)? | You, with legal advisor | no |
| Official wording of the personal data protection notice | You, with legal advisor | no |
| Is owner data based on the contract with the venue, or must owners also consent separately? | You, with legal advisor | no |
| Requests to delete data or withdraw consent before the delete-account brief exists: admin handles them manually. Is this enough? | You | no |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
