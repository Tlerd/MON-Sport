---
style: ste80
lang: en
---

# F-017: Web UI per DESIGN.md

Status: accepted
Source:

- `DESIGN.md` on `main` (PR #98): tokens, components, `SlotGrid`, 390px rule.
- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`:
  - Inputs and Quality: "Web, works well at 390px screen width".
  - UC-2: each available time slot has a "Gọi chủ sân" button, and the booking page shows the text "App mới ra mắt. Hãy gọi chủ sân và xem kỹ thông tin trước khi đặt."
  - UC-7: match shows the price per slot and the label "Đã xác nhận" or "Chưa xác nhận".
  - Assumptions: a booking is in 30-minute increments, and can span across 17:00.
- `PROGRESS.md`, Next step (2): a brief to bring the new web UI to `main`.
- Experimental branch `exp/ui-c-web`: build that passed 5 test rounds (agy and Claude Code, 2026-10-22 and 2026-10-23).

## Goal

Users, venue owners, and admin use the web app with the new UI per `DESIGN.md` at 390px, 1024px, and 1440px screen widths. All existing features still work as before.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Mobile app in `apps/mobile` | ADR 0006 is still Proposed, and the intake leaves Android and iOS apps out of scope | After the user approves ADR 0006 |
| Changing API, schema, or business rules | This brief changes screens only | Not planned |
| Dark mode | `DESIGN.md` has no dark tokens yet | When `DESIGN.md` has dark tokens |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Venue opens 06:00–23:00 | User opens `SlotGrid` for 2026-11-21, not today | The grid shows 3 period buttons: Sáng 06–12, Chiều 12–17, Tối 17–23. The grid shows only slots of one period. Test: `apps/web/src/components/SlotGrid.test.tsx` |
| AC-2 | `now` = `2026-11-20T03:33:00Z` (10:33 Asia/Ho_Chi_Minh, BR-27), venue opens 06:00–23:00 | User opens `SlotGrid` for 2026-11-20 | The Morning period is selected. Slots from 06:00 to 10:30 are disabled (past). The 11:00 slot is available and clickable. The test passes with `TZ=UTC`. Test: `apps/web/src/components/SlotGrid.test.tsx` |
| AC-3 | Venue opens 06:00–23:00, court 1 is available all day | User selects the 16:30 slot of court 1 in the Afternoon period, selects duration "1 giờ" (value `60`), then clicks the Evening period button | The summary shows "16:30–17:30". In the Evening period, the 17:00 slot of court 1 has the selected state. Test: `apps/web/src/app/BookPage.test.tsx` (new) |
| AC-4 | Venue has phone number 0912345678, no slot selected yet | User opens the Book screen of that venue | The screen shows the full text "App mới ra mắt. Hãy gọi chủ sân và xem kỹ thông tin trước khi đặt." Test: `apps/web/src/app/BookPage.test.tsx` |
| AC-5 | Same as AC-4 | User selects an available slot | Next to the submit request button, there is a `tel:0912345678` link with the text "Gọi chủ sân". Test: `apps/web/src/app/BookPage.test.tsx` |
| AC-6 | Lobby has a match priced at 50.000 đ per slot, booking unconfirmed, 4/4 slots | User opens the Lobby | The match card shows price "50.000" with "/suất", the label "Chưa xác nhận", and the label "Đầy" next to it, without replacing the label. Test: `apps/web/src/features/matches/Lobby.test.tsx` |
| AC-7 | User opens the Lobby | The screen renders | The filter chip row (sport, date) appears before the list and before the detail pane in the DOM. Test: `apps/web/src/features/matches/Lobby.test.tsx` |
| AC-8 | User has 3 unread notifications | The top bar renders | The bell is a Lucide `Bell` icon (an `svg`, no emoji). The button has the name "Thông báo, 3 chưa đọc" and the number 3. Test: `apps/web/src/features/notifications/Notifications.test.tsx` |

Check with skill `verify-flow` at 390px, 1024px, and 1440px (`DESIGN.md`): no screen is wider than the viewport (`document.documentElement.scrollWidth <= innerWidth`). Screens: `/`, `/phong-cho`, `/lich-cua-toi`, `/dang-nhap`, `/chu-san/yeu-cau`, `/chu-san/lich`, `/chu-san/doanh-thu`, `/chu-san/don-vi`, `/admin`. Attach the report and screenshots to the step 2 PR.

## Contract

Unchanged. `packages/shared` stays the same.

## Data

Unchanged.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Tokens, icons, and base components | `apps/web/src/app/tokens.css`, `apps/web/src/components/`, `apps/web/src/main.tsx`, `apps/web/index.html`, `apps/web/package.json`, `pnpm-lock.yaml`, `scripts/design-tokens.mjs` | AC-1, AC-2 in `apps/web/src/components/SlotGrid.test.tsx` |
| 2 | Shell, router, and screens | `apps/web/src/app/`, `apps/web/src/features/`, `.agents/skills/verify-flow/`, `PROGRESS.md`, `docs/en/tien-do.md` | AC-3 to AC-5 in `apps/web/src/app/BookPage.test.tsx`, AC-6 and AC-7 in `Lobby.test.tsx`, AC-8 in `Notifications.test.tsx`, all existing tests of `apps/web`, and `verify-flow` passes in check `image` |

CI runs `verify-flow` on each PR (check `image`). Therefore, step 2 updates the flows in `.agents/skills/verify-flow/` for the new shell in the same PR: sign in at `/dang-nhap`, and wait for the user name in the account area of the new shell (`.who .name`) instead of the heading "Chào <tên>". The two files changed for this: `.agents/skills/verify-flow/scripts/lib.mjs` (function `login`) and `.agents/skills/verify-flow/references/flows/player-request.md`. The flow still checks the same booking statuses: PENDING, CONFIRMED, REJECTED, CANCELLED, and 409 when the slot is already taken.

## Edit boundaries

- May edit: the paths in "Build order".
- Leave unchanged without approval: `apps/api/`, `packages/shared/`, `apps/mobile/`, `DESIGN.md`, `docs/en/requirements/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| An existing screen loses a feature when changing the shell | Step 2, `apps/web/src/app/router.tsx` | Test names and the count of `AC-n` tests in `apps/web` stay the same before and after. Only tests in the "Tests with updated selectors" list may change selectors, without changing what they check. Reviewer compares test names against that list |
| Player phone number leaked (BR-20) | Step 2, match card | Match card shows only the venue phone number. Reviewer checks |
| Horizontal overflow at 390px | Step 2 | `verify-flow` at 3 screen sizes |

No change to money, locks, or schema. Step 2 displays personal data (player names), so the review round also runs skill `rule-review`.

## Tests with updated selectors

The new shell changes text and roles of several elements, so the following tests may update their selectors. Coder greps every `*.test.tsx` under `apps/web/src` for each changed label. If another selector needs an update, add a row here in the same PR, and Reviewer checks that row. Each test still checks the same feature.

| Test | Old selector | New selector | Reason |
|---|---|---|---|
| `apps/web/src/app/App.test.tsx` | `findByText('Chào Bình')` | `findByRole('heading', { name: 'Chủ sân' })` | Venue owner sidebar replaces greeting |
| `apps/web/src/app/App.test.tsx` (admin) | `findByText('Chào Admin')` | `findByRole('heading', { name: 'Chủ sân' })` | Admin sidebar replaces greeting. Admin screen opens on the "Chủ sân" tab |
| `apps/web/src/app/App.test.tsx` | button `'Doanh thu'` | link `/Doanh thu/` | Tab becomes a navigation item with a route |
| `apps/web/src/features/matches/Lobby.test.tsx` | `getByLabelText(/^Môn thể thao/)`, `/^Ngày chơi/` | click sport chip and date chip | Select box becomes a chip row |
| `apps/web/src/features/notifications/Notifications.test.tsx` | button name `'Thông báo'` | `/Thông báo/` | Button name includes unread count (AC-8) |
| `apps/web/src/app/App.test.tsx` | bell button `name: 'Thông báo'` | `name: /Thông báo/` | Button name includes unread count (AC-8) |
| `apps/web/src/features/notifications/Notifications.test.tsx` | `getByText('🔔')` | `getByRole('button', { name: /Thông báo/ })` | Bell is a Lucide icon, no longer an emoji (AC-8) |
| `apps/web/src/app/App.test.tsx` (login form) | screen shows at `/` | click navigation link `Đăng nhập` first | App uses router, so test opens the page first |
| `apps/web/src/app/App.test.tsx` (register, AC-25) | screen shows at `/` | click navigation link `Đăng nhập` first | App uses router, so test opens the page first |
| `apps/web/src/app/App.test.tsx` (AC-16) | screen shows at `/` | click navigation link `Phòng chờ` first | App uses router, so test opens the page first |
| `apps/web/src/app/App.test.tsx` (AC-13) | screen shows at `/` | click navigation links `Lịch của tôi`, `Trận đã vào` first | App uses router, so test opens the page first |
| `apps/web/src/app/App.test.tsx` (notification bell) | screen shows at `/` | click navigation bell button `Thông báo` first | App uses router, so test opens the page first |

## Assumptions

1. Both steps exceed 400 lines, because most of the code is CSS and screens already on `exp/ui-c-web`. Splitting smaller would break screens midway.
2. Steps 1 and 2 take code from `exp/ui-c-web`, except `DESIGN.md` and the reload logic of `Notifications.tsx`, because `main` already has newer versions (PR #98, #94, #101). From that branch, `Notifications.tsx` takes only the `Bell` icon, the button name with unread count, and the `icon-button` and `count-badge` classes.
3. The "Dùng app MONSPORT trên điện thoại" bar does not appear on the web while ADR 0006 is not Accepted.
4. AC-3 uses the selection method from `exp/ui-c-web`: one start slot and one duration selector (30 minutes per step). Price is still calculated by the API (normal hours and peak hours from 17:00). This is not a new rule.
5. "Today" time and past slots are calculated in `Asia/Ho_Chi_Minh` (BR-27), not the machine timezone.
6. `scripts/design-tokens.mjs` is run manually when `DESIGN.md` changes, and pins the version of the `@google/design.md` package. It is not in `pnpm check`.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Approve ADR 0006 (mobile PWA app) | User | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
- `verify-flow` passes at 390px, 1024px and 1440px.
