---
style: ste80
lang: en
---

# F-040: Weekly recurring booking on the mobile app

Status: accepted
Source: `docs/en/briefs/2026/11/2026-11-12-F-030-dat-co-dinh-hang-tuan.md` (web and API are done, W2, UC-16, BR-54). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md` ("port to app"). `PROGRESS.md`, step 1. Issue #317.

## Goal

On the `/app/` app, the venue owner opens the "Enter phone booking" sheet in "Court Schedule", turns on "Repeat weekly", and selects the number of weeks (2 to 12, default 4) to create a weekly booking series.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| API, schema, `packages/shared` | F-030 is done. Contract is sufficient | Unchanged |
| Cancel the entire series or edit a series | Web does not have it either (F-030) | When users need it |
| F-031, F-032 on the app | Each feature has its own brief | Later brief |
| Create a real booking series in `verify-flow` | Avoid leaving many next-week bookings on `VERIFY_VENUE` | Unchanged |

## Rules

1. Use `RECURRING_MIN_WEEKS`, `RECURRING_MAX_WEEKS`, `ALL_WEEKS_TAKEN`, `vnDateString` from `@monsport/shared`. Text matches web: "Repeat weekly", "Weeks", "Created <n> sessions", "Skipped <m> overlapping sessions: <dd/mm>".
2. Call `api()` with `json:` when there is a body.
3. Tap targets and select fields are at least 44px high. The page and sheet do not scroll horizontally at 360px and 390px.
4. Keep every code file (excluding tests) at 300 lines or fewer: extract the recurring UI to `RecurringFields.tsx` and the message-building helper to `packages/client/src/owner-schedule.ts`.

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | "Enter phone booking" sheet is open | View the sheet and tap "Save booking" when repeat is not turned on | Has "Repeat weekly" field (unchecked), does not show "Weeks" field, price label is "Price", sends `POST /api/owner/bookings` |
| AC-2 | Sheet is open | Turn on "Repeat weekly" | Shows "Weeks" field with options 2 to 12 (default 4) and price label changes to "Price per session" |
| AC-3 | Turn on "Repeat weekly", select 3 weeks | Tap "Save booking" (API returns `created` with 3 sessions, `skipped` empty) | Sends `POST /api/owner/bookings/recurring` with `weeks: 3`; `onSaved` receives message `"Created 3 sessions"` |
| AC-4 | API returns `created` with 2 sessions and `skipped` with 1 session on 2026-11-20 | Save on "Court Schedule" | `ScheduleScreen` shows `"Created 2 sessions. Skipped 1 overlapping session: 20/11"` and reloads courts + bookings |
| AC-5 | API returns 409 `ALL_WEEKS_TAKEN` ("All sessions are already booked") | Tap "Save booking" | Sheet stays open and shows that exact error message (`role="alert"`), does not close the sheet like `TAKEN_409` |
| AC-6 | Screens 390x812 and 360x800 | Open sheet, turn on "Repeat weekly", select number of weeks | Select field and "Weeks" field are at least 44px high; no horizontal scroll. `verify-flow` `mobile-owner-schedule` checks this UI at both screen sizes then turns off repeat before saving a single booking |

## Allowed paths

- `packages/client/src/owner-schedule.ts` and `packages/client/src/owner-schedule.test.ts`
- `apps/mobile/src/features/owner/PhoneBookingSheet.tsx`, `PhoneBookingSheet.test.tsx`
- `apps/mobile/src/features/owner/RecurringFields.tsx` (new)
- `apps/mobile/src/features/owner/ScheduleScreen.tsx`, `ScheduleScreen.test.tsx`
- `.agents/skills/verify-flow/scripts/mobile-owner-schedule.mjs` and `references/flows/mobile-owner-schedule.md`
- `docs/en/briefs/2026/11/2026-11-21-F-040-app-mobile-dat-co-dinh.md`, `PROGRESS.md`, `COMPLETED.md`, `@map.md`

## Steps

1. `feat/317-1-mobile-recurring-booking`: AC-1 to AC-6. One PR: small feature, only changes client helper and screens.

## Review

One new Reviewer for the PR (`node scripts/agy-run.mjs --strong-only --mode plan`). Changes screens, so run `verify-flow` locally before the PR. Does not touch money, schema, or new personal data (`rule-review` is not required).

## Assumptions

| Assumption | Why |
|---|---|
| Skip overlapping sessions and report `dd/mm` dates like web (F-030) | Decided as default in `HUMAN_DECISIONS.md` row 57 |
| Number of weeks from 2 to 12, default 4 | Matches web F-030 and `HUMAN_DECISIONS.md` row 58 |
| `verify-flow` only checks the recurring UI then turns it off before tapping save | Do not create 4 weeks of bookings on `VERIFY_VENUE` after each deploy |
