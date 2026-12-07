---
style: ste80
lang: en
---

# F-021: My schedule tab on the mobile app

Status: accepted
Source: `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md` (step 5, split in two), UC-6, UC-8 flow 8.2, BR-11, BR-12, BR-20. `docs/en/briefs/2026/10/2026-10-27-F-020-app-mobile-dat-san.md` assigns viewing and cancelling a booking to this tab. Decision to split F-021 (My schedule) from F-022 (Lobby): see "Assumptions" item 1.

## Goal

A logged-in user opens the "My schedule" tab on `/app/`, views bookings and joined matches grouped by Upcoming, Joined matches, and History, and cancels a cancellable booking. Verify with `verify-flow --app mobile` at 360px and 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Lobby tab: match feed, joining a match, SSE | Real-time work has its own risks. This tab needs no new API and no SSE | F-022 |
| Leaving a match and host cancelling a match (UC-8 flow 8.1, UC-9) | These are match actions. They stay with the Lobby tab so one place holds match rules | F-022 |
| Changing the API or schema | `GET /api/bookings/mine`, `POST /api/bookings/:id/cancel`, and `GET /api/matches/joined` are enough | Not needed |
| Changing `apps/web` to use the new functions in `packages/client` | Web runs correctly. Keep the change small | A later `chore` brief |
| Merging the status label map into `packages/shared` | Web keeps its own copy. Merging is cleanup and does not change behavior | A later `chore` brief |
| Live updates via SSE or periodic polling | Avoids extra connections and requests (limit of 40 SSE streams per instance). The app reloads when opening the tab, when returning to the screen, and after cancelling | When real users ask for it |
| Joined matches past their start time | The list keeps only upcoming matches. Past bookings live in History | Open question 1 |
| In-app notifications (Notifications tab) | Belongs to F-013 on web and a separate brief for the app | Notifications tab brief |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | A guest who is not logged in opens `/app/lich-cua-toi` | The screen finishes loading | Shows "Log in to see your schedule" and a "Log in" button. Tapping the button opens the login sheet. After logging in, the list loads without reloading the page |
| AC-2 | A logged-in user, `GET /api/bookings/mine` and `GET /api/matches/joined` return data | Opens the tab | Shows 3 chips: "Upcoming", "Joined matches", "History". "Upcoming" is selected. Tapping another chip switches the list and keeps that chip selected |
| AC-3 | `now` = 02/11/2026 10:00 (UTC+7). Booking A `PENDING` starts at 20:00 the same day. B `CONFIRMED` starts at 08:00 the same day. C `CANCELLED` starts tomorrow. D `REJECTED` starts tomorrow. E `EXPIRED` starts tomorrow. F `CONFIRMED` starts at 09:30 and ends at 10:30 the same day | `splitMine(rows, now)` runs, in `TZ=UTC` and `TZ=America/New_York` | Upcoming has only A. History has B, C, D, E, F (an in-progress booking belongs to History). The result is the same in both time zones |
| AC-4 | Upcoming has 3 bookings starting at 18:00, 07:00, 12:00 the same day. History has 3 bookings on 3 different days | The list renders | Upcoming is sorted by start time ascending: 07:00, 12:00, 18:00. History is sorted by start time descending |
| AC-5 | A `PENDING` booking for "Court 1", venue "Cầu lông An Phú", 20:00–21:00 on 03/11/2026, `priceTotal` 120000, with match `joinedCount` 3, `capacity` 10 | The card renders | The card shows the venue name, "Court 1", date, "20:00–21:00", "120.000đ", status label "Pending confirmation", and the line "Open match: 3/10 slots". The card does not show the player's phone number (BR-20) |
| AC-6 | The user has no upcoming bookings | Opens the "Upcoming" chip | Shows "No upcoming bookings" and a "Book a court" button. Tapping the button goes to `/app/`. The "Joined matches" and "History" chips have their own empty messages: "You have not joined any matches", "No history yet" |
| AC-7 | A `PENDING` booking starting in 3 hours | Taps "Cancel", then "Cancel booking" in the confirmation sheet | The "Cancel this booking?" sheet shows the court, time, and price. Tapping confirm sends `POST /api/bookings/:id/cancel`. The card moves to History with the label "Cancelled" |
| AC-8 | `now` = 02/11/2026 10:00 (UTC+7). A `CONFIRMED` booking starts at 17:00 the same day (7 hours). A `CONFIRMED` booking starts at 16:00 the same day (exactly 6 hours). A `CONFIRMED` booking starts at 15:00 the same day (5 hours). Each card gets its decision from `userCancelDecision` in `packages/shared` | The three cards render | The 17:00 card and the 16:00 card have a "Cancel" button (`ALLOW`). The 15:00 card has no "Cancel" button and has a "Call venue owner to cancel" link to the venue's `tel:` (`CALL_OWNER`) (BR-11, BR-12) |
| AC-9 | Cancel returns 409 "Booking này không hủy được nữa". Another time cancel returns 401 | Confirms cancel | For 409: the sheet shows the API message and the list reloads. For 401: the sheet closes, the login sheet opens and shows "Your session has expired. Please log in again." |
| AC-10 | `now` = 02/11/2026 10:00 (UTC+7). `GET /api/matches/joined` returns 5 matches. T1 has `hostId` equal to the user. T2 is hosted by someone else, `status` `OPEN`, `joinedCount` 4 of `capacity` 10, starting at 20:00 tomorrow. T3 is hosted by someone else, `status` `FULL`, `joinedCount` 10 of 10, starting at 18:00 in 2 days. T4 is hosted by someone else, `status` `CANCELLED`, starting tomorrow. T5 is hosted by someone else, `status` `OPEN`, starting at 08:00 the same day | `joinedByOthers(matches, userId, now)` runs, then opens the "Joined matches" chip | The function returns T2 then T3, sorted by start time ascending. T1, T4, T5 do not appear (the host sees their match on the booking card). T2 shows "4/10 slots". T3 shows "10/10 slots" and the label "Full" (from `status` `FULL`). Each card shows the host name, venue name, court, time, and either "Confirmed" or "Unconfirmed" based on `bookingStatus`. No phone number appears |
| AC-11 | The user has role `OWNER` | Opens `/app/lich-cua-toi` | The app redirects to `/app/chu-san/yeu-cau` |
| AC-12 | The list has loaded. The tab is hidden and then shown again (`visibilitychange`). Another time the API has a network error | The tab becomes visible again. Another time on initial load | When the tab becomes visible again: the list reloads once. On error: shows "Could not load" and a "Retry" button. Tapping the button reloads |
| AC-13 | `mobile-history` flow of `verify-flow`: the seeded player logs in and opens "My schedule" at 360px and 390px | The flow runs | The page has no horizontal scroll. Tap targets are at least 44px high |
| AC-14 | Same flow: before opening the tab, the flow submits a `PENDING` booking for tomorrow via `POST /api/bookings`, so it can run again after every deploy | Taps "Cancel" and confirms | The card leaves "Upcoming" and appears in "History" with the label "Cancelled". The `verify-flow` report records 0 failed steps |
| AC-15 | A `PENDING` booking starting in 3 hours, with an `OPEN` match and `joinedCount` 3 | The card renders | The card has no "Cancel" button. The card shows the line "This booking has a match. Cancel the match on the web or in the Lobby tab when available." The same card with `match.status` `FULL` also has no "Cancel" button. A `CONFIRMED` booking starting in 5 hours with an `OPEN` match shows the "Call venue owner to cancel" link, same as web. A booking with `match` equal to `null` or `CANCELLED` still has the "Cancel" button (BR-17) |

## Contract

No changes to `packages/shared` and no changes to the API.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `GET /api/bookings/mine` | unchanged | none | 200 `MyBookingView[]` (sorted by `createdAt` descending, so the app sorts it again). 401 |
| `POST /api/bookings/:id/cancel` | unchanged | none | 200 `MyBookingView`. 400 · 403 · 404 · 409 with a Vietnamese message. 401 |
| `GET /api/matches/joined` | unchanged | none | 200 `MatchView[]` (includes matches hosted by the user, and past matches). 401 |
| `splitMine`, `sortUpcoming`, `sortHistory`, `joinedByOthers` in `packages/client/src/my-bookings.ts` | new | `rows`, `now` (and `userId` for `joinedByOthers`) | Pure functions, with tests running in `TZ=UTC` and `TZ=America/New_York`. Cancellation rules use the existing `userCancelDecision` in `packages/shared/src/booking-time.ts` (`ALLOW`, `CALL_OWNER`, `NONE`), without rewriting it. The server remains the final check |

## Data

No table changes.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Pure app functions: `splitMine`, two sort functions, `joinedByOthers` | `packages/client/src/my-bookings.ts`, `packages/client/src/my-bookings.test.ts`, `packages/client/src/index.ts` | AC-3, AC-4, filtering and sorting parts of AC-10 |
| 2 | My schedule screen, Upcoming and History chips: booking card, empty state, guest, venue owner, reload | `apps/mobile/src/features/my/`, `apps/mobile/src/app/router.tsx` | AC-1, AC-2, AC-5, AC-6, AC-11, AC-12 |
| 3 | Joined matches chip: match card | `apps/mobile/src/features/my/` | AC-10 (screen part) |
| 4 | Cancel booking and `verify-flow` flow | `apps/mobile/src/features/my/`, `.agents/skills/verify-flow/references/flows/mobile-history.md`, `.agents/skills/verify-flow/scripts/mobile-history.mjs`, `.agents/skills/verify-flow/scripts/run.mjs`, `PROGRESS.md` | AC-7, AC-8, AC-9, AC-13, AC-14, AC-15 |

Steps 2, 3, and 4 share `apps/mobile/src/features/my/` and run sequentially, not in parallel.

## Edit boundaries

- May edit: the paths in the "Build order" table, and `PROGRESS.md` in the last step.
- Leave unchanged without approval: `apps/web/`, `apps/api/`, `packages/shared/`, `prisma/`, and `apps/mobile/src/features/venues/`, `apps/mobile/src/features/bookings/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Personal data: player phone numbers exposed to unauthorized users (BR-20) | Booking card in step 2 and match card in step 3 | Tests AC-5 and AC-10 check that the DOM has no phone number. Only `venuePhone` (public) appears |
| Cancellation rule mismatch between app and server (BR-11, BR-12) | Button in step 4 | The app uses `userCancelDecision` from `packages/shared`, the same function as server and web. Test AC-8 at the exact 6-hour boundary. Error 409 shows the server message |
| Cancelling a booking also cancels its match and notifies players (BR-17) | "Cancel" button in step 4 | AC-15: a booking with an `OPEN` or `FULL` match has no "Cancel" button. Cancelling a match belongs to F-022 |
| Two places split "Upcoming" and "History" differently | `splitMine` in step 1 | One single function and tests in two time zones (AC-3) |
| Session expires while cancelling | Step 4 | AC-9 reopens login and keeps the list |

## Assumptions

1. Split F-021 (My schedule) from F-022 (Lobby). Reason: My schedule needs no new API and no SSE, so it is built first with lower risk. Lobby needs SSE and hits the 40-stream limit per instance. Reversible by merging the two briefs.
2. A booking with a match (where the user is the host) appears on the booking card with an "Open match" line. The "Joined matches" chip does not list matches hosted by the user. Reason: `GET /api/matches/joined` returns host matches too, so the same match would appear twice.
3. The "Joined matches" chip keeps only matches that have not started and are not cancelled. Reason: History is only about bookings, and past matches would make the list long.
4. The confirmation deadline shown on the card is the deadline computed by the server, if `MyBookingView.confirmDeadline` has a value. If not, the deadline line does not appear.
5. Cancelling a booking uses a confirmation sheet, because cancellation is irreversible. Leaving a match is not in this brief, so it needs no confirmation yet.
6. A venue owner opening this tab goes to `chu-san/yeu-cau`, same as F-020. An admin sees the "Use web for admin" screen of `App`.
7. When the user logs in from this tab, the list loads immediately without leaving the page.
8. A booking belongs to "Upcoming" only when its start time is after `now`. An in-progress booking belongs to "History". Reason: the user can no longer cancel or change a booking that has started.
## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Do joined matches past their start time appear in History? Default: no (Assumptions 3) | User | none |
| Does the host want to see their own match on the "Joined matches" chip or on the booking card as now? Default: booking card (Assumptions 2) | User | AC-5, AC-10 |
| Does splitting step 5 of the mobile plan into two briefs (F-021 and F-022) match what you want? Default: split (Assumptions 1) | User | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
