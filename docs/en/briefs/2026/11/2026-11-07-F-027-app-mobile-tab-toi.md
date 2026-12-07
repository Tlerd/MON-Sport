---
style: ste80
lang: en
---

# F-027: Mobile app "Tôi" tab: register, profile, log out

Status: accepted
Source: `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md` ("Tab theo vai trò" table, "Tôi" column), UC-1 (flow 1.0), BR-28, BR-29, BR-30, BR-31. `docs/en/briefs/F-003-*` (register API and `PRIVACY_NOTICE` text). `docs/en/briefs/2026/10/2026-10-23-F-019-khung-app-mobile.md` ("Tôi" tab only has log in and log out). Decisions follow "Autonomy" in `AGENTS.md`: see "Assumptions".

## Goal

A guest opens the "Tôi" tab on `/app/toi`, registers an account with name, phone number, password, and the consent checkbox, and enters the app logged in. A logged-in user sees their name and role. Verify with `verify-flow --app mobile` at 360px and 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Google, SMS OTP, and Zalo login | Waiting for F-004 step 4 and F-018. `HUMAN_DECISIONS.md` item 11 | After F-004 and F-018 |
| Show phone number in profile | `SessionUser` does not have a phone number. Adding it changes the API and `packages/shared`, and it is personal data (BR-29) | Later brief |
| Edit name, change password, delete account | No API yet. Admin deletes manually (item 6) | Not planned |
| Button to enable Web Push on the app | Web `sw.js` keeps scope `/`. `HUMAN_DECISIONS.md` item 15 | Later brief |
| Modify API, schema, or `packages/shared` | `POST /api/auth/register` and `GET /api/auth/me` are enough (F-003) | Not needed |
| Change `apps/web` | Web works correctly | Not needed |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Guest not logged in | Open `/app/toi` | Sees the "Đăng nhập" button and the "Tạo tài khoản" button |
| AC-2 | Guest on the "Tôi" tab | Tap "Tạo tài khoản" | The "Tạo tài khoản" sheet opens. The sheet has "Tên", "Số điện thoại", and "Mật khẩu" fields. The sheet has all 5 paragraphs of `PRIVACY_NOTICE` from `@monsport/shared`. The "Tôi đồng ý với thông báo bảo vệ dữ liệu cá nhân" checkbox is unchecked |
| AC-3 | Sheet from AC-2 with name "Lan", phone `0912345678`, password `Sanbong#2026`, consent checkbox checked | Tap "Tạo tài khoản" | The app sends one `POST /api/auth/register` with `{ name: "Lan", phone: "0912345678", password: "Sanbong#2026", consent: true }`. The button is disabled while waiting. On success: the sheet closes and the app calls `refresh()` of `session.tsx`, which calls `GET /api/auth/me` |
| AC-4 | Sheet from AC-2, consent checkbox unchecked | Tap "Tạo tài khoản" | The app does not call the API. The sheet shows `Messages.consent` ("Bạn cần đồng ý với thông báo bảo vệ dữ liệu cá nhân") |
| AC-5 | Sheet from AC-3. The API returns in turn: 409 "Số điện thoại này đã có tài khoản". 400 `Messages.weakPassword`. 429 `Messages.tooManyAttempts`. Network error | Tap "Tạo tài khoản" | The sheet stays open, the button is re-enabled, and the entered data stays. The sheet shows the exact `ApiError.message`, not a hardcoded string. One `it.each` test runs all 4 cases. Network error: "Không kết nối được. Thử lại sau" |
| AC-6 | User Lan (`USER`) logged in | Open `/app/toi` | Sees name "Lan", role label "Người chơi", and the "Đăng xuất" button. Does not see the "Đăng nhập" button |
| AC-7 | Venue owner Bình (`OWNER`) logged in | Open `/app/toi` | The role label is "Chủ sân" |
| AC-8 | Logged-in user on the "Tôi" tab | Tap "Đăng xuất" | The app calls `POST /api/auth/logout`, then shows the "Đăng nhập" and "Tạo tài khoản" buttons again |
| AC-9 | Guest has the "Đăng nhập" sheet open | Tap "Tạo tài khoản" inside the login sheet | The login sheet closes and the "Tạo tài khoản" sheet opens. The "Tạo tài khoản" sheet has a "Đã có tài khoản? Đăng nhập" button that does the reverse |
| AC-10 | 360px screen | Open the "Tạo tài khoản" sheet | The page is not wider than the viewport. Every button is at least 44px tall. The sheet scrolls when the keyboard opens |

## Contract

Unchanged. The app uses `POST /api/auth/register` (201 `SessionUser` · 400 text from `Messages` · 409 duplicate phone · 429 `tooManyAttempts`), `GET /api/auth/me`, and `POST /api/auth/logout`.

## Data

Unchanged.

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | "Tạo tài khoản" sheet | `apps/mobile/src/features/auth/RegisterSheet.tsx`, `apps/mobile/src/features/auth/RegisterSheet.test.tsx` | AC-2 to AC-5, AC-10 |
| 2 | "Tôi" tab: profile, register button, switch between the two sheets | `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/auth/ToiScreen.test.tsx`, `apps/mobile/src/features/auth/LoginSheet.tsx` | AC-1, AC-6 to AC-9 |
| 3 | Live flow `mobile-account` (log in, view profile, log out) and `PROGRESS.md` | `.agents/skills/verify-flow/**` | Flow runs in CI `image` |

## Edit boundaries

- May edit: the paths in "Build order", `PROGRESS.md`, `HUMAN_DECISIONS.md`, `@map.md`.
- Leave unchanged without approval: `apps/api/**`, `packages/shared/**`, `apps/web/**`, `.dependency-cruiser.cjs`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Personal data and consent (BR-29) | `RegisterSheet.tsx` | The app sends `consent: true` only when the user checks the box. Test AC-4 blocks sending when unchecked. Reviewer reads in a fresh session |
| Password | `RegisterSheet.tsx` | `type="password"`, `autoComplete="new-password"`. The app does not write the password to logs, URLs, or `localStorage` |
| Live screenshot exposes phone number | `mobile-account` flow | Mask the name in the live screenshot (as in F-025 D-1). The flow uses a test account and does not create a new account on live |

## Assumptions

- Role labels: `USER` is "Người chơi", `OWNER` is "Chủ sân". `ADMIN` does not reach this tab because the app blocks admin (F-019 AC-13).
- The register sheet shares `Sheet` and the style of `LoginSheet`. There is no separate register screen.
- The `mobile-account` flow only logs in with a test account, because registering on live creates real data.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| None | | |

## Done when

- Every AC has a passing test with its label in the name.
- `pnpm check` passes on the last pull request.
- The Reviewer round of "Risks and reviews" is complete.
