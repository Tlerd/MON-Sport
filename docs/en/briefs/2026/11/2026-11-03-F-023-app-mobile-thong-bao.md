---
style: ste80
lang: en
---

# F-023: Notifications tab on mobile app

Status: built
Source: `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md` (tabs by role, steps 5 and 6), UC-14, BR-27. `docs/en/briefs/F-013` (in-app notifications API and web screen). `docs/en/briefs/F-014` (Web Push). Decisions per "Autonomy" in `AGENTS.md`: see "Assumptions".

## Goal

Users and venue owners open the "Notifications" tab on `/app/thong-bao`, view the notification list, mark notifications as read, open the related booking, and see the unread count on the tab bar. Verify with `verify-flow --app mobile` at 360px and 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Change API or schema | `GET /api/notifications`, `POST /api/notifications/:id/read`, and `POST /api/notifications/read-all` are enough (F-013) | Not needed |
| Button to enable Web Push on the app | The app service worker is in the `/app/` scope. Web Push for the app needs a separate decision: see "Open questions" | Next brief, after the project owner answers question 1 |
| Notifications for new events (join match, leave match, time reminder) | `NotificationType` has 4 types (`BOOKING_REQUESTED`, `BOOKING_CONFIRMED`, `BOOKING_REJECTED`, `MATCH_CANCELLED`). Adding a type requires changing the intake | When the project owner asks |
| Delete or archive notifications | The API does not have this action | Not planned |
| Venue owner "Requests" count and venue owner screens | Belongs to the venue owner screens brief (step 6 of the plan) | Venue owner brief |
| Notifications for `ADMIN` accounts | Admins do not use the app: the app shows "Use web to administer" | Unchanged |
| Change `apps/web` | Web works correctly | Not needed |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Logged-in `USER`. `GET /api/notifications` returns `unreadCount` 2 and 3 items, newest first: N1 `BOOKING_CONFIRMED` unread, N2 `MATCH_CANCELLED` unread, N3 `BOOKING_REJECTED` read | Open `/app/thong-bao` | Shows 3 cards in the exact order. Each card has `title`, `message`, venue name, court name, and time formatted as "HH:mm - HH:mm on DD/MM/YYYY" (BR-27). Unread cards have a dot and a different background from read cards. The "Notifications" tab bar shows badge "2". Opening the tab sends exactly one `GET /api/notifications`, counting both the app shell and the screen. The app shell does not reload while the Notifications screen is open (AC-7) |
| AC-2 | Same list. Another time an empty list. Another time an API network error | Open the tab | Empty case: shows "No notifications yet". Error case: shows "Could not load" and a "Retry" button. Clicking the button reloads. When a list is already shown and a later reload fails: the old list stays, and the app shows no error |
| AC-3 | Unauthenticated guest | Open `/app/thong-bao` | Shows "Log in to view notifications" and a "Log in" button that opens the login sheet. The app does not call `GET /api/notifications` |
| AC-4 | Same list as AC-1 | Tap card N1 | The app sends `POST /api/notifications/N1/read` and waits for the response. On success: card N1 becomes read, and the badge drops to "1". Then the app opens the target screen of `notificationTarget`: `USER` goes to `/app/lich-cua-toi`. On network error or 404: the app still opens the target screen, the card stays unread, and the badge stays "2". For a read card (N3): the app does not send `POST`, it only opens the target screen |
| AC-5 | Venue owner (`OWNER`). Unread `BOOKING_REQUESTED` card | Tap the card | The app sends `POST /api/notifications/:id/read`, then opens `/app/chu-san/yeu-cau`. A venue owner must not go to `/app/lich-cua-toi`. This is a temporary "Coming soon" screen until the venue owner screens brief |
| AC-6 | Same list as AC-1, `unreadCount` 2 | Tap "Mark all read" | The app sends `POST /api/notifications/read-all` once. Every card becomes read, and the badge disappears. The button is disabled while waiting. When `unreadCount` is 0, the "Mark all read" button is disabled and sends no request. On network error: cards keep their old state and show "Could not mark as read. Retry." |
| AC-7 | Tab open, `unreadCount` 0. After 15 seconds the API returns one more unread item | 15 seconds pass | The list reloads and shows the new item, badge "1". When the tab is hidden (`visibilitychange`), the app stops reloading. When the tab becomes visible again, the app reloads once immediately and resumes the 15-second cycle. When leaving the Notifications screen, the app stops the screen cycle. While the Notifications screen is open, only one 15-second cycle runs: the app shell cycle pauses |
| AC-8 | A slow load returns after the user taps "Mark all read" | The slow list arrives | The app discards the slow list. The badge does not revert to the old count (same request-numbering rule as web) |
| AC-9 | `USER` is on the "Book court" tab, with 2 unread notifications on the server | App opens and after 15 seconds | Badge "2" appears on the "Notifications" tab bar without opening that tab. This count comes from `GET /api/notifications` and `unreadCount`. Unauthenticated guests and `ADMIN` accounts do not call the API and see no badge. Counts above 99 show "99+" (`TabBar`). The app shell only loads when the tab is visible, and pauses when the Notifications screen is open |
| AC-10 | Session expired: API returns 401 | Open the tab or tap a card | The login sheet opens and shows "Your session has expired. Please log in again." The list stays on the screen. After logging in, the app reloads the list |
| AC-11 | Logged-in `ADMIN` account | Open `/app/thong-bao` | Shows "Use web to administer" as on every tab. The app does not call `GET /api/notifications` |
| AC-12 | List at 360px and 390px. Very long venue name and `message` | Tab open | No horizontal scroll. Each card and button is at least 44px tall. Long text wraps and does not overflow |
| AC-13 | `mobile-notifications` flow of `verify-flow`: seeded venue owner logs in, seeded player sends a booking request, venue owner opens "Notifications" at 360px and 390px | Flow runs | The venue owner sees the "New booking request" card for the booking created by the flow, the badge increases, and tapping the card goes to `/app/chu-san/yeu-cau`. The page has no horizontal scroll. The report records 0 failed steps. The flow only modifies data it created (`test-` booking) |
| AC-14 | `notificationTarget(role, item)` | Call with role and type | Target table: `USER` with any type goes to `/lich-cua-toi`. `OWNER` with any type goes to `/chu-san/yeu-cau`. `ADMIN` or no role: `null` (opens no screen) |
| AC-15 | `unreadBadge(count)` | Call with 0, 1, 99, 100 | Returns `""`, `"1"`, `"99"`, `"99+"` |

## Contract

No changes to `packages/shared` and no changes to the API.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `GET /api/notifications` | unchanged | none | 200 `NotificationsListResponse` (`unreadCount`, `items`, newest first). 401. Role `USER`, `OWNER`, `ADMIN` |
| `POST /api/notifications/:id/read` | unchanged | none | 200 `NotificationReadResponse`. Idempotent. 400 when `id` is not a UUID. 401. 404 when notification does not exist or belongs to someone else |
| `POST /api/notifications/read-all` | unchanged | none | 200 `NotificationReadAllResponse` (`count`). 401 |

The new part lives in `packages/client`: pure functions `notificationTarget(role, item)` (the app path of a notification) and `unreadBadge(count)` ("", number, or "99+"). Web keeps its own copy.

## Data

No changes. No new tables, no migrations.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Pure functions: `notificationTarget`, `unreadBadge` | `packages/client/src/notifications.ts`, `packages/client/src/notifications.test.ts`, `packages/client/src/index.ts` | AC-14, AC-15 |
| 2 | Notifications screen: list, empty state, error, guest, admin, mark as read, "Mark all read", 15-second reload, discard slow list. `App.tsx` adds `setUnreadNotifications` to the shell context so the screen reports the unread count to the badge | `apps/mobile/src/features/notifications/`, `apps/mobile/src/app/router.tsx`, `apps/mobile/src/app/App.tsx`, `apps/mobile/src/app/App.test.tsx` | AC-1 to AC-8, AC-10, AC-11, AC-12 |
| 3 | App shell loads unread count every 15 seconds, "99+" badge, and `verify-flow` flow | `apps/mobile/src/app/App.tsx`, `apps/mobile/src/app/App.test.tsx`, `apps/mobile/src/components/TabBar.tsx`, `apps/mobile/src/components/TabBar.test.tsx`, `.agents/skills/verify-flow/references/flows/mobile-notifications.md`, `.agents/skills/verify-flow/scripts/mobile-notifications.mjs`, `.agents/skills/verify-flow/scripts/run.mjs`, `PROGRESS.md` | AC-9, AC-13 |

Steps 2 and 3 share `App.tsx` and run sequentially, not in parallel. The app shell and the Notifications screen do not load at the same time: the screen owns the list while it is open, and the shell owns the count while it is closed.

## Edit boundaries

- May edit: the paths in the "Build order" table, and `PROGRESS.md` in the final step. `@map.md` is updated with `pnpm map`.
- Leave unchanged without approval: `apps/web/`, `apps/api/`, `packages/shared/`, `prisma/`, `apps/mobile/src/features/venues/`, `apps/mobile/src/features/bookings/`, `apps/mobile/src/features/lobby/`, `apps/mobile/src/features/my/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Personal data: `message` contains venue name and another person's time | Cards in step 2 | The API only returns notifications of the user themselves (`req.user.id`). Test AC-1 only uses data from the API. The app does not assemble content from elsewhere |
| Venue owner or player goes to the wrong screen | `notificationTarget` in step 1 | A single function, tested by role and type (AC-4, AC-5). `MATCH_CANCELLED` and `BOOKING_*` types for `USER` go to My Schedule |
| Wrong badge after slow request | Steps 2 and 3 | Number requests and discard stale results (AC-8) |
| 15-second reload runs when tab is hidden, wasting battery and data | Step 2 | AC-7 tests that a hidden tab stops the cycle |
| `refreshCounts` in `App.tsx` currently only counts venue owner requests, not notifications | Step 3 | AC-9 requires the app to count `unreadCount` from the API |

Does not touch money, concurrency, or schema. Does not need `rule-review`.

## Assumptions

1. Tapping a card marks it as read, then opens the related screen. Reason: the card has nowhere else to lead, and the mobile app uses tabs instead of a drawer. Web only marks as read and does not switch screens.
2. Reload every 15 seconds when the tab is visible, like web (`RELOAD_MS`). Reason: keep the same behavior. SSE for notifications requires changing the API.
3. Venue owners have a "Notifications" tab (mobile app plan). Their cards go to "Requests", currently a temporary "Coming soon" screen until the venue owner screens brief.
4. Web Push on the app is not in this brief. Reason: the `/app/` service worker scope needs a separate decision.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Does Web Push run on the `/app/` app? The subscription is currently bound to web's `sw.js` in the `/` scope | Project owner | No (later brief) |
| The API only returns the 50 newest notifications (`LIST_LIMIT`), while `unreadCount` counts all unread notifications, so the badge can be larger than the list. Is a "Load more" button needed? | Project owner | No |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The flow `mobile-notifications` runs in the check `image`.
