---
style: ste80
lang: en
---

# F-041: Web usage notice for staff on the mobile app

Status: accepted
Source: `docs/en/briefs/2026/11/2026-11-12-F-031-tai-khoan-nhan-vien.md` (web and API are done, W3, UC-17, BR-55). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md` ("port to app"). `PROGRESS.md`, step 1. Issue #319.

## Goal

On the `/app/` app, a `STAFF` account sees the "Use web for staff" screen with a link to the staff web page and a "Log out" button. The screen has no tab bar and does not call background APIs for venue owners or players.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Court schedule / request interface for staff on `/app/` | Per F-031 and `PROGRESS.md`, staff use the web | When users need it |
| API, schema, `packages/shared` | F-031 is done | Unchanged |
| F-032 (reputation score) on the app | Each feature has its own brief | Later brief |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | A staff member (`role: 'STAFF'`) is logged in | Open `/app/` (any path) | Shows the heading "Use web for staff", the description "The staff interface is only supported on a web browser.", the link "Go to staff web page" pointing to `/chu-san/yeu-cau`, and no tab bar |
| AC-2 | The staff member is on the "Use web for staff" screen | Click "Log out" | The button height is at least 44px and calls `logout()` |
| AC-3 | The staff member is logged in | Open `/app/` and wait for the 15-second cycle | Does not call `GET /api/notifications` or `GET /api/owner/bookings?status=PENDING` |

## Allowed paths

- `apps/mobile/src/app/App.test.tsx`
- `docs/en/briefs/2026/11/2026-11-21-F-041-app-mobile-nhan-vien.md`, `PROGRESS.md`, `COMPLETED.md`, `@map.md`

## Steps

1. `feat/319-1-mobile-staff`: AC-1 to AC-3. The screen in `App.tsx` already exists. This PR adds the brief, automated tests, and updates the completion status.

## Review

One fresh Reviewer for the PR (`node scripts/agy-run.mjs --strong-only --mode plan`). Do not change UI or API code.

## Assumptions

| Assumption | Why |
|---|---|
| Staff continue to use the web and only see a redirect notice on `/app/` | Per `PROGRESS.md` step 1 and the non-goal of F-031 |
