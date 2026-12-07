---
style: ste80
lang: en
---

# F-022: Lobby tab on mobile app

Status: draft
Source: `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md` (step 5, split in two), UC-7, UC-8, UC-9, BR-15 to BR-20, BR-27. `docs/en/briefs/F-011` and `F-012` (Lobby API and web). `docs/en/briefs/2026/10/2026-10-31-F-021-app-mobile-lich-cua-toi.md` delegates joining, leaving, and canceling a match to this tab. Decisions per "Autonomy" in `AGENTS.md`: see "Assumptions".

## Goal

Users open the "Lobby" tab on `/app/`, view the open matches feed, filter by sport and date, join or leave a match, and see matches update immediately. The host opens a match from their booking and cancels the match. Verify with `verify-flow --app mobile` at 360px and 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Modify API or schema | `GET /api/matches`, `GET /api/matches/stream`, `GET /api/matches/joined`, `GET /api/matches/:id`, `POST /api/matches`, `POST /api/matches/:id/join`, `/leave`, `/cancel` are sufficient (F-011, F-012) | Not needed |
| Player phone numbers on screens of non-hosts | BR-20. The API already hides them. The app only shows `phone` when `viewerRole` is `HOST` | Unchanged |
| Chat, player ratings, invite friends | Outside the intake | No plan |
| Change `apps/web` to use the new functions of `packages/client` | Web works correctly. Keep changes small | A later `chore` brief |
| In-app notifications (Notifications tab) | Belongs to F-013 on web and a separate brief for the app | Notifications tab brief |
| Payment and cost splitting | The first version takes no payment (intake). The app only shows the price per slot | No plan |
| Edit slot count or price of an opened match | The API does not have this action | When the user requests it |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `now` = 02/11/2026 10:00 (UTC+7). `GET /api/matches` returns 3 `OPEN` matches: M1 badminton 20:00 tomorrow, `joinedCount` 4 of `capacity` 10, `pricePerSlot` 40000, `bookingStatus` `CONFIRMED`. M2 football 18:00 in 2 days, `joinedCount` 6 of 14, `bookingStatus` `PENDING`. M3 badminton 07:00 today (past). `USER` user has joined M4, football 19:00 tomorrow, `FULL`: `GET /api/matches/joined` returns M4, `GET /api/matches` does not return M4 | Open `/app/phong-cho` | See M4, M1, M2 in ascending start time order (the feed merges matches from `GET /api/matches` with `OPEN` or `FULL` matches that have not started from `GET /api/matches/joined`, deduplicating by `id`). M3 does not appear. Card M1 has host name, venue name, court, date, "20:00–21:00", "4/10 slots", "40.000đ/slot", "Confirmed" badge, "Join match" button. Card M2 has "Unconfirmed" badge. Card M4 has "Full" and "You joined" badges, no "Join match" button. Badges are rendered in `features/lobby/`. Unauthenticated guests do not call `GET /api/matches/joined` |
| AC-2 | Same list. Sport chips "All", "Badminton", "Football" and date chips are present | Tap "Football" chip, then M2's date chip | Each tap sends `GET /api/matches?sport=FOOTBALL`, then `GET /api/matches?sport=FOOTBALL&date=<date>`. Only matching cards appear. M4 (football, tomorrow) appears under "Football" and its date, and is hidden under "Badminton" or another date: `lobbyMatches` applies sport and date to joined matches as well, because the server only filters the feed. Tapping an active chip again clears that filter. Dates are calculated in `Asia/Ho_Chi_Minh` (BR-27); results are identical under `TZ=UTC` and `TZ=America/New_York` |
| AC-3 | The API returns an empty list. Another time the API has a network error | Open tab. Another time open tab | Empty case: see "No matches yet" and a "Book court" button to `/app/`. Error case: see "Could not load" and a "Retry" button. Tapping the button reloads. When `GET /api/matches` succeeds but `GET /api/matches/joined` fails: the public feed still appears. A 401 error opens the login sheet as in AC-8. Any other error (5xx, 403, network error) shows the feed without joined matches, with a "Retry" line. "Retry" only reloads `GET /api/matches/joined` |
| AC-4 | Tab is open. SSE stream `/api/matches/stream` sends a `match` event | Event arrives | The list reloads once, even if multiple events arrive within 500 ms. A `ping` event does not reload. When the tab is hidden (`visibilitychange`), the app closes the stream. When the tab becomes visible again, the app opens a new stream and reloads the list once. When leaving the Lobby tab, the app closes the stream |
| AC-5 | Browser has no `EventSource`. Another time the stream sends a `ping` then an `error` event (server closes because full, browser reconnects per `retry`) | Tab opens | The list still appears, with no error. The hook creates `EventSource` exactly once until the tab is hidden and shown again, and does not recreate it in `onerror`. Showing the tab after hiding reloads the list once |
| AC-6 | Unauthenticated guest, card M1 | Tap "Join match" | Login sheet opens. The app does not call `POST /api/matches/M1/join`. After logging in, the app calls `join` once for M1 |
| AC-7 | Logged-in `USER` user, card M1 not joined. `GET /api/matches/joined` does not contain M1 | Tap "Join match" | Sends `POST /api/matches/M1/join`. On success: card M1 shows "5/10 slots" and "You joined" badge, button changes to "Leave match". Button is disabled while pending. After an SSE event and reload, M1 still shows "You joined", because the app loads `GET /api/matches/joined` together with the feed |
| AC-8 | `join` returns 409 "Match is full". Another time returns 409 "You are already in this match". Another time returns 401 | Tap "Join match" | On 409: see the API message in the detail sheet or error line on the card, and the list reloads. On 401: login sheet opens and shows "Session expired. Please log in again." |
| AC-9 | User has joined M1 (not host), M1 starts in 3 hours | Tap "Leave match", then "Leave match" in confirmation sheet | "Leave this match?" sheet shows court, time. Confirming sends `POST /api/matches/M1/leave`. Card returns to "4/10 slots" and "Join match" button. A 409 error "Start time reached, can no longer leave match" appears in the sheet and the list reloads (BR-18) |
| AC-10 | Tap the body of card M1 (not the button) as a logged-in user | Detail sheet opens | Sends `GET /api/matches/M1`. Sheet shows the list of `ACTIVE` players by name. Non-host users see no phone numbers (BR-20). Unauthenticated guests see "Log in to view players" and the app does not call `GET /api/matches/M1` |
| AC-11 | User is host of M1, `viewerRole` `HOST`, player A has `phone` | Open detail sheet | See A's name and phone number as a `tel:` link. No "Leave match" button (BR-18). Has "Cancel match" button |
| AC-12 | Host opens detail sheet of M1 | Tap "Cancel match", then "Cancel match" in confirmation sheet | "Cancel this match?" sheet states that the match and its booking will be canceled (BR-17). Confirming sends `POST /api/matches/M1/cancel`. Card leaves the feed. A 409 error shows the API message. A 401 error opens the login sheet |
| AC-13 | `now` = 02/11/2026 10:00 (UTC+7). In "My schedule": `PENDING` booking starting in 3 hours, `match` is `null`. `CONFIRMED` booking starting in 5 hours, `match` is `null`. Booking with `OPEN` or `FULL` match. `PENDING` booking past start time. `CANCELLED`, `REJECTED`, `EXPIRED` bookings | Cards appear | Only the first two bookings have an "Open match" button (`match` is `null`, status `PENDING` or `CONFIRMED`, and `startAt` after `now`). A `CANCELLED` match cannot be reopened because each booking has only one match (409 "This booking already has a match") |
| AC-14 | "Open match" sheet of booking `B1` | Enter slot count 8 and price 30000, tap "Open match" | Sends `POST /api/matches` with `{ bookingId, capacity: 8, pricePerSlot: 30000 }`. On success: sheet closes, "My schedule" list reloads, card shows "Open match: 1/8 slots". Slot count outside 2 to 30 or negative price: button is disabled and shows "Slot count from 2 to 30" or "Invalid price per slot", no request sent. A 409 or 403 error shows the API message |
| AC-15 | User with `OWNER` or `ADMIN` role opens Lobby tab | Tab opens | Sees feed like a guest. "Join match" button and card body open a screen "Use a player account to join matches". The app does not call `join`, `GET /api/matches/joined`, or `GET /api/matches/:id` (server returns 403 because of `@Roles('USER')`) |
| AC-16 | Match cards at 360px and 390px | Tab opens | No horizontal scroll. Chips and buttons are at least 44px tall. Long venue names wrap without overflowing |
| AC-17 | `mobile-lobby` flow of `verify-flow`: seeded player logs in, opens "Lobby" at 360px and 390px | Flow runs | Page has no horizontal scroll. Tap targets are at least 44px tall. The flow opens a match on a booking it created, sees the match card in the feed, opens the detail sheet (no "Leave match" button because host), and cancels that match. Report records 0 failed steps. The flow only modifies data it created |
| AC-18 | `USER` user is in M4 (`FULL`, not host, starts in 3 hours). Another time user is host of M4 | Open card M4 and detail sheet | Player has "Leave match" button (BR-18). Host has "Cancel match" button (BR-17). Both buttons work as in AC-9 and AC-12. After leaving, M4 returns to `OPEN` and remains in the feed. After host cancels, M4 leaves the feed |

## Contract

Do not change `packages/shared` and do not change the API.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `GET /api/matches` | unchanged | `?sport=&date=` | 200 `MatchView[]` (only `OPEN` matches, `matches.service.ts`). 400 |
| `GET /api/matches/stream` | unchanged | none | SSE: `match` event when a match changes, `ping` keeps connection alive. Maximum 40 streams per instance. Over limit: one `ping` with `retry` then stream ends |
| `GET /api/matches/joined` | unchanged | none | 200 `MatchView[]` (matches where the user has an `ACTIVE` row, including matches they host). 401 · 403. App loads together with the feed when user is `USER` |
| `GET /api/matches/:id` | unchanged | none | 200 `MatchDetailView`. 400 (id is not UUID) · 401 · 403 (`OWNER`, `ADMIN`) · 404 |
| `POST /api/matches` | unchanged | `{ bookingId, capacity, pricePerSlot }` | 201 `MatchView`. 400 · 401 · 403 · 404 · 409 "This booking already has a match", "Can only open a match on a pending or confirmed booking", "Request is being processed, please try again" |
| `POST /api/matches/:id/join` | unchanged | none | 200 `MatchDetailView`. 400 · 401 · 403 · 404 · 409 "Match is full", "You are already in this match", "This match can no longer be joined", "Request is being processed, please try again" |
| `POST /api/matches/:id/leave` | unchanged | none | 200 `MatchDetailView`. 400 · 401 · 403 · 404 · 409 "Host cannot leave match. Cancel the match instead", "Start time reached, can no longer leave match", "This match can no longer be left", "You are not in this match", "Request is being processed, please try again" |
| `POST /api/matches/:id/cancel` | unchanged | none | 200 `MatchView`. 400 · 401 · 403 (`OWNER`, `ADMIN`) · 404 (caller is not host) · 409 server message |
| `lobbyMatches`, `matchesForDay`, `lobbyChips` (pure functions) in `packages/client/src/lobby.ts` | new | `rows` (feed), `joinedRows`, `now`, `sport` and `date` filters | Pure functions with tests running under `TZ=UTC` and `TZ=America/New_York`. Merge `rows` with `OPEN` or `FULL` rows from `joinedRows`, deduplicating by `id`. Keep all rows with `startAt` after `now` (both `rows` and `joinedRows`). Apply `sport` and `Asia/Ho_Chi_Minh` date (`packages/shared/src/booking-time.ts`) to joined rows. Sort by `startAt` ascending. Flag "joined" for rows from `joinedRows` and "host" from `hostId`. Server remains the final check |

## Data

Do not change any tables.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Pure functions for feed and SSE stream hook `useLobbyStream` | `packages/client/src/lobby.ts`, `packages/client/src/lobby.test.ts`, `packages/client/src/index.ts`, `apps/mobile/src/features/lobby/useLobbyStream.ts`, `apps/mobile/src/features/lobby/useLobbyStream.test.ts` | AC-1 (filter and sort), AC-2 (date), AC-4, AC-5 |
| 2 | Lobby screen: feed merged with joined list, sport and date chips, empty and error states, `phong-cho` route | `apps/mobile/src/features/lobby/`, `apps/mobile/src/app/router.tsx` | AC-1, AC-2, AC-3, AC-15, AC-16 |
| 3 | Join, leave, detail, host cancel match | `apps/mobile/src/features/lobby/` | AC-6, AC-7, AC-8, AC-9, AC-10, AC-11, AC-12, AC-18 |
| 4 | Open match from "My schedule" and `verify-flow` flow | `apps/mobile/src/features/my/`, `.agents/skills/verify-flow/references/flows/mobile-lobby.md`, `.agents/skills/verify-flow/scripts/mobile-lobby.mjs`, `.agents/skills/verify-flow/scripts/run.mjs`, `PROGRESS.md` | AC-13, AC-14, AC-17 |

Steps 2, 3, and 4 run sequentially, not in parallel. Step 1 does not touch `apps/mobile` outside `features/lobby/`.

## Edit boundaries

- May edit: the paths in the "Build order" table, and `PROGRESS.md` in the last step.
- Leave unchanged without approval: `apps/web/`, `apps/api/`, `packages/shared/`, `prisma/`, `apps/mobile/src/features/venues/`, `apps/mobile/src/features/bookings/`, `apps/mobile/src/features/auth/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Personal data: player phone numbers exposed to non-hosts (BR-20) | Detail sheet in step 3 | App only shows `phone` when `viewerRole` is `HOST`. Test AC-10 checks DOM has no phone numbers for players and guests. API already hides numbers. Review in a fresh session, because it touches personal data |
| Race condition on last slot (BR-15) | "Join match" button in step 3 | Server locks and performs final check. App disables button while pending and shows 409. Do not increment `joinedCount` without server response |
| SSE stream limit exhausted (40 streams per instance) | `useLobbyStream` in step 1 | Close stream when tab is hidden and when leaving tab. Do not recreate `EventSource` in `onerror`: browser reconnects per server `retry`. AC-4 and AC-5 |
| Canceling match also cancels booking and notifies players (BR-17) | "Cancel match" button in step 3 | Confirmation sheet states the consequence. Only host sees the button. Server checks permission: non-hosts receive 404, roles other than `USER` receive 403 |
| Reload loop from burst of SSE events | Step 1 | Debounce events within 500 ms (AC-4). An in-flight request does not open a second concurrent request |
| Session expires when joining, leaving, canceling, or opening a match | Steps 3 and 4 | AC-6, AC-8, AC-12 reopen login |
| `verify-flow` flow modifies real data | Step 4 | AC-17: flow only creates, then cancels, a match on a booking it created. Find card by id, not by text content. Test data has `test-` prefix when named |

## Assumptions

1. The feed merges `GET /api/matches` (only `OPEN` matches) with `OPEN` or `FULL` matches that have not started from `GET /api/matches/joined`, deduplicating by `id`, sorted by start time ascending. Reason: users in a full match still need to see it to leave (BR-18) or cancel (BR-17), and the public API does not return full matches. Non-participants do not see full matches: showing full matches to everyone requires changing the API, left for later. Revise by changing the API and the `lobbyMatches` filter.
2. The "Join match" button appears on the card. The card body opens the detail sheet. Reason: the most common action needs a single tap. Revise by combining both places.
3. Joining a match needs no confirmation sheet, because leaving is allowed until start time (BR-18). Leaving and canceling a match need confirmation, because canceling a match is irreversible.
4. Date chips are 7 days starting from today, in `Asia/Ho_Chi_Minh`, using `dayChipLabel` from `packages/client`. Reason: same as the Book court tab (F-020). No date selected means viewing all dates.
5. SSE only opens when the Lobby tab is visible and active. The `match` event only signals a change, so the app reloads the list instead of patching individual cards. Reason: simple and correct, and web does the same. The 500 ms debounce threshold is an assumption and can be tuned.
6. The host sees their own match in the feed like others, with a "You are the host" badge and a "Cancel match" button instead of "Join match". Reason: hosts still want to see open matches. Open question 1.
7. Venue owners and admins view the feed like guests. "Join match" and the card body for these roles only show a message, without calling the API. Reason: all match actions other than the list and stream are only for the `USER` role (`@Roles('USER')`, "Permissions" section of the intake).
8. "Open match" is on the booking card in "My schedule" (UC-7), because a match is tied to a booking. Default slot count is 10 for all sports, and users can edit it. Default price is 0.
9. After F-022 is done, line AC-15 of F-021 ("Cancel match on web or in the Lobby tab when available") remains true, including for `FULL` matches, because the feed merges joined matches (Assumptions 1, AC-18).

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Does the host want to see their own match in the feed? Default: yes (Assumptions 6) | User | AC-1, AC-11 |
| Is the default match price 0 or the court price divided equally by slot count? Default: 0 (Assumptions 8) | User | AC-14 |
| Are push notifications needed for the host when someone joins or leaves? Default: no. F-013 and F-014 already send in-app and Web Push notifications | User | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
