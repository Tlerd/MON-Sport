---
style: ste80
lang: en
---

# F-014: Web Push Notifications

Status: accepted
Source:

- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`:
  - UC-14: "Notifications go through Web Push. On iPhone, the user must "Add to Home Screen" (iOS 16.4 or later)".
  - The UC-14 event table has 3 rows:
    - New booking request to the venue owner.
    - Request confirmed or rejected to the booker.
    - Match cancelled to everyone in the match.
  - UC-14 Acceptance: "You submit a booking request. The venue owner's phone receives a Web Push within 30 seconds".
  - Data retention table: "Notifications and Web Push subscriptions | Device data | Until the user unsubscribes".
  - "Assumptions" section: "The app has an in-app notification list, together with Web Push".
- `docs/en/briefs/2026/10/2026-10-19-F-013-thong-bao-trong-app.md`: Non-goals defer Web Push to F-014. F-013 created the `Notification` table and 4 `NotificationType` values.
- `docs/en/adr/0004-*.md`: `pg_notify` trigger plus `LISTEN` on each Cloud Run instance, emitted after the transaction commits.
- `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-20: do not expose phone numbers outside authorized viewers.
  - BR-29: the user agrees to the privacy notice upon registration.
- `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `Notification` (id, userId, type, bookingId, matchId, readAt, createdAt).

## Goal

A user enables Web Push on a device. When a UC-14 event occurs, that device shows a system notification, even when the app is closed.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Notifications for new events outside the 4 types of UC-14 | Intake specifies only 4 types | When intake adds them |
| Configuring which notification types are pushed | Intake does not require it | When requested |
| Quiet hours, notification grouping, or badge counts on the icon | Intake does not require it | When requested |
| Resending push notifications lost when no instance is listening | PostgreSQL `NOTIFY` is not durable. The in-app notification list is sufficient | When a durable queue exists |
| Editing the privacy notice content (`PRIVACY_NOTICE`) | Legal question, item 4 of `PROGRESS.md` | After the user decides |
| Sending via Zalo, SMS, or email | Intake marks as out of scope | Later version |
| Dedicated notification settings page | One button in the notification drawer is enough for v1 | When there are more options |

## Assumptions

Intake leaves the following points open. The brief chooses the safer option. The user can change them later.

1. **Consent.** The user clicks the "Receive notifications on this device" button and accepts the browser permission dialog. These two actions are the consent. The system does not subscribe automatically.
2. **One device, one person.** A browser has only one `endpoint` per origin. When another person logs in on the same browser and enables Web Push, the `PushSubscription` row transfers to that person.
3. **Limit.** Each person has at most 5 subscriptions. The 6th subscription deletes that person's oldest subscription.
4. **Always show a notification.** On every push, the service worker always calls `showNotification`, even when the app window is open. Safari requires every push to show a notification, otherwise it revokes the subscription.
5. **Content.** The title and body use `formatNotificationContent` like in-app notifications. They contain only the venue name, court name, and time. They contain no user name or phone number (BR-20).
6. **Delivery method.** Each API instance runs `LISTEN`. A trigger calls `pg_notify` when a `Notification` row is inserted. Whichever instance receives it first "claims" the row with `UPDATE ... SET pushedAt = now WHERE pushedAt IS NULL RETURNING`. Only one instance sends.
7. **Best-effort delivery.** A send failure does not fail the booking creation request. The in-app notification still exists.
8. **SSRF prevention.** The `endpoint` is sent by the user, and the server will call it. The server accepts only `https` with hosts of known push services. The list is in `packages/shared/src/push.ts`.
9. **Locked users.** The system does not send to users with `lockedAt` or `deletedAt`.
10. **Missing VAPID keys.** When `VAPID_PUBLIC_KEY`, `VAPID_PRIVATE_KEY`, or `VAPID_SUBJECT` is missing, the feature is disabled. The API still runs normally and the button in the app is hidden. The API reads these three variables on each request and when starting the sender.
11. **CPU always allocated.** By default Cloud Run throttles an instance's CPU when no request is running. Push sending runs right after the response, so it could be delayed past 30 seconds or lost. After step 2 merges, set the flag with `gcloud run services update monsport --region asia-southeast1 --no-cpu-throttling` (billed by instance uptime). `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md` documents this command. This decision is recorded in `docs/en/adr/2026/10/2026-10-20-0005-thong-bao-web-push.md`. If the user does not accept the cost, replace it with sending inside the write request itself, which is a different brief.
12. **Urgency and expiry.** Each push is sent with `urgency: 'high'` and a `TTL` of 3600 seconds. A phone offline for more than 1 hour does not receive old notifications.
13. **Log out.** Logging out on the web unsubscribes the device's Web Push before destroying the session. The next person logging in on the same device does not receive the previous person's notifications.
14. **Only the owner re-syncs.** When enabled, the web stores the enabling user's `userId` in `localStorage`. Each time the app opens, the web resends the subscription only if that `userId` matches the logged-in user. If it differs or is missing (for example, the previous user's session expired without logging out, or `localStorage` was cleared), the web calls `unsubscribe()` and shows the enable button again. This prevents a subscription row from automatically transferring to someone who did not click the button.
15. **Database connections.** The sender uses 1 additional `LISTEN push` connection per instance, alongside the 1 `LISTEN lobby` connection of F-012. With 2 instances, the total is 4 `LISTEN` connections. The coder checks Prisma's connection pool size against the `db-f1-micro` limit (25) and records the numbers in the ADR.

## Acceptance criteria

Shared sample data:
- User "An" (`0901234567`, `USER`) and venue owner "Bình" (`0912345678`, `OWNER`).
- Bình's venue "Cầu lông A", with "Court 1".
- Sample endpoint: `https://fcm.googleapis.com/fcm/send/abc123`. Sample `p256dh` and `auth` keys in valid format.
- Tests replace the real sender with a fake sender that records each call.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Test sets `process.env.VAPID_PUBLIC_KEY` before the first call, and deletes it before the last call | An calls `GET /api/push/public-key`. An unauthenticated guest calls the same route. Another time, the variable is deleted | An receives 200 `{ publicKey }`. The guest receives 401. When the key is missing, An receives 404 "Push notifications are not enabled" |
| AC-2 | An has no subscriptions | An calls `POST /api/push/subscriptions` with the sample endpoint and two keys | 201. There is exactly 1 `PushSubscription` row for An. Calling again with the same endpoint returns 200 and still 1 row |
| AC-3 | Sample endpoint currently belongs to An. Bình logs in on the same browser | Bình calls `POST /api/push/subscriptions` with the same endpoint | That row belongs to Bình. An has no subscriptions left |
| AC-4 | Invalid body, one case per call: endpoint `http://fcm.googleapis.com/x`, `https://internal.example.com/x`, `https://169.254.169.254/x`, `https://fcm.googleapis.com:8443/x`, `https://user:pw@fcm.googleapis.com/x`, `https://fcm.googleapis.com.evil.com/x`, `https://evilnotify.windows.com/x`, and missing `keys.auth` | An calls `POST /api/push/subscriptions` | Each time 400 "Invalid data". No row is created. Two valid endpoints `https://wns2-par02p.notify.windows.com/x` and `https://web.push.apple.com/x` are accepted |
| AC-5 | An has 5 subscriptions `e1` through `e5`, created sequentially, and the test `Clock` advances 1 second after each | An adds a 6th subscription `e6` | An has 5 subscriptions: `e2` through `e6`. `e1` is deleted. Order is determined by `(createdAt, id)` |
| AC-6 | An has a subscription. Bình has subscription `e-binh` | An submits a booking request for "Court 1" | The fake sender receives exactly 1 call, to `e-binh`, within 30 seconds. Send options include `urgency: 'high'` and `TTL: 3600`. Title and body match the in-app `BOOKING_REQUESTED` notification. Payload contains no phone number |
| AC-7 | An has a subscription. There are 3 events: Bình confirms a booking of An, Bình rejects another booking of An, and Lan (host, has a subscription) cancels a match that An joined | Each event occurs | Confirmation and rejection: 1 send to An for each event. Match cancellation: 1 send to each person who receives the in-app `MATCH_CANCELLED` notification, including An and Lan |
| AC-8 | Two `PushService` instances listen to the same database. An has 1 subscription | The system inserts 1 `Notification` row for An | The fake sender is called exactly 1 time across both instances. `Notification.pushedAt` has a value |
| AC-9 | The push service returns 410, or 404, for An's subscription | The system sends a notification to An | That `PushSubscription` row is deleted. The request that created the notification still succeeds |
| AC-10 | The push service returns 500, or does not respond within the timeout (`PUSH_TIMEOUT_MS` variable, default 10000, test sets 200) | The system sends a notification to An | An's subscription remains intact. The in-app notification still exists. The request that created the notification still succeeds |
| AC-11 | There are 3 users: Chi has no subscription, Mai has a subscription but `lockedAt` has a value, and An has a subscription | Each person receives a notification | Chi and Mai get no send calls and no errors. An gets 1 send call |
| AC-12 | Server is missing VAPID keys | Start the API, then An submits a booking request | The API starts. `pg_stat_activity` has no session with `application_name` = `monsport-push` on the current database, after the test waits (with a timeout) for AC-8 sessions to close completely. The booking request succeeds. No send calls occur |
| AC-13 | Web: browser has `PushManager`, permission is default (not yet asked), server has Web Push enabled | An opens the notification drawer and clicks "Receive notifications on this device" | Web requests permission, registers `/sw.js`, reads the key from `/api/push/public-key`, calls `subscribe` with `userVisibleOnly: true`, then `POST /api/push/subscriptions`. The button changes to "Turn off notifications on this device". `localStorage` records An's `userId` |
| AC-14 | Web: An has enabled Web Push | An clicks "Turn off notifications on this device" | Web calls `unsubscribe` and `DELETE /api/push/subscriptions` with the endpoint. The button returns to "Receive notifications on this device" |
| AC-15 | Web: notification permission is `denied` | An opens the notification drawer | No enable button. Web shows "The browser is blocking notifications. Please re-enable them in your browser settings" |
| AC-16 | Web: browser lacks `PushManager` (iPhone not added to Home Screen, or Zalo's in-app browser) | An opens the notification drawer | Web shows the hint "This browser does not support notifications yet. On iPhone, tap Share, then Add to Home Screen, then open the app from the icon. On Android, open the app in Chrome". No enable button |
| AC-17 | `sw.js` runs in a mock service worker environment (`apps/web/src/sw.test.ts` loads `../public/sw.js` into a mock `self`) | A `push` event carries `{ title, body }`. Another `push` event carries data that cannot be parsed as JSON. Then a `notificationclick` event | `push` calls `showNotification(title, { body })` inside `event.waitUntil`. Corrupted data still shows a fallback notification "MONSPORT: You have a new notification". `notificationclick` closes the notification and opens or focuses the `/` window |
| AC-18 | `manifest.webmanifest`, three PNG icon files, and `index.html` | `apps/web/src/pwa.test.ts` reads the files | Manifest has `name` = `MONSPORT`, `start_url` = `/`, `display` = `standalone`, and 192 and 512 PNG icons. `index.html` has `link rel="manifest"` and `link rel="apple-touch-icon"` pointing to an existing 180 PNG file |
| AC-20 | Web: An has enabled Web Push and is logged in | An clicks "Log out" | Web calls `unsubscribe` and `DELETE /api/push/subscriptions` before calling `POST /api/auth/logout`. Errors in the first two steps do not block logging out |
| AC-21 | Web: `GET /api/push/public-key` returns 404 | An opens the notification drawer | No enable button and no hint about Web Push |
| AC-22 | Web: permission is `granted`, browser already has a subscription (keys may have rotated). First case: `localStorage` records An's `userId`. Second case: `localStorage` records Bình's `userId` while An is logged in (and vice versa) | First case: An opens the app. Third case: `localStorage` has no key. Second and third cases: the logged-in user opens the app | First case: web calls `POST /api/push/subscriptions` with the current subscription once (upsert) and the button shows "Turn off notifications on this device". Second and third cases: web does not call `POST`, calls `unsubscribe()`, and the button shows "Receive notifications on this device" |
| AC-23 | Web: An has the app open and the notification bell shows 0 unread. Bình submits a booking request for An's venue, so the server adds an unread notification for An | First case: the service worker receives a push and notifies the open window with `postMessage({ type: 'push-received' })`. Second case: the tab becomes visible (`visibilitychange`) or the window receives `focus`. Third case: 15 seconds pass while the tab is visible. Fourth case: a background fetch fails with a network error. Fifth case: the tab is hidden, then 15 seconds pass or `focus` fires. Sixth case: a slow background fetch starts before An clicks "Mark all as read" and responds after the POST finishes | First through third cases: web calls `GET /api/notifications` and the bell shows 1 unread without An clicking anything. Fourth case: the old list remains visible. Fifth case: web does not call `GET`. Sixth case: the bell still shows 0 unread. When `matchAll` fails, `showNotification` still runs. Simultaneous `visibilitychange` and `focus` call `GET` only once. If a push arrives while a fetch is running, the web fetches once more as soon as that fetch finishes. A fetch hanging over 30 seconds does not block subsequent fetches |
| AC-24 | Bình has 52 notifications, of which 51 are unread | Bình calls `GET /api/notifications` | The list has the 50 newest notifications, newest first. `unreadCount` is 51, counting rows beyond the 50 rows. Reason: each visible tab calls this API every 15 seconds |
| AC-19 | F-014 migration has run | Insert a `Notification` row on the test database, with an open `LISTEN` session | The session receives an event whose payload is that row's `id` and nothing else. The `PushSubscription` table has a unique `endpoint` |

## Contract

1. File `packages/shared/src/push.ts` (new), exported from `packages/shared/src/index.ts`:

- `PUSH_HOST_ALLOWLIST`: list of allowed hosts, and function `isAllowedPushEndpoint(url: string): boolean`. The function returns `false` and throws no error for any string. Rules:
  - Parse with `new URL(url)`. Protocol is `https:`.
  - No port (`port === ''`), no `username`, and no `password`.
  - `hostname` equals an exact host in the list, or ends with a dot plus a suffix in the list. A suffix must have a leading dot, so `evilnotify.windows.com` is rejected.
  - Exact hosts: `fcm.googleapis.com`, `updates.push.services.mozilla.com`, `web.push.apple.com`.
  - Suffixes: `.push.apple.com`, `.notify.windows.com`, `.push.services.mozilla.com`.
  - When rejecting, log only the host, never the full endpoint.
- `PushSubscribeRequest`:
  ```ts
  endpoint: z.string().max(2048).refine(isAllowedPushEndpoint)
  keys: z.object({ p256dh: z.string().min(1).max(200), auth: z.string().min(1).max(100) })
  ```
- `PushUnsubscribeRequest`:
  ```ts
  endpoint: z.string().max(2048)
  ```
- `PushPublicKeyResponse`:
  ```ts
  publicKey: z.string().min(1)
  ```
- `PushPayload` (push payload):
  ```ts
  title: z.string()
  body: z.string()
  notificationId: z.uuid()
  ```

2. Endpoints, all logged-in roles (`USER`, `OWNER`, `ADMIN`):
- `GET /api/push/public-key`: 200 `PushPublicKeyResponse`. 401 if unauthenticated. 404 "Push notifications are not enabled" when keys are missing.
- `POST /api/push/subscriptions`: body `PushSubscribeRequest`. 201 when created, 200 when endpoint already exists. 400 "Invalid data". 401. 404 when keys are missing.
- `DELETE /api/push/subscriptions`: body `PushUnsubscribeRequest`. Deletes only the caller's own row. 204, even if the endpoint does not exist or belongs to someone else (does not leak existence). 401.

3. API environment variables: `VAPID_PUBLIC_KEY`, `VAPID_PRIVATE_KEY`, `VAPID_SUBJECT`, and `PUSH_TIMEOUT_MS` (default 10000). Cloud Run already has the three VAPID variables set (2026-10-20). `apps/api/.env.example` adds placeholder lines without real values.

4. Send options (step 2): `urgency: 'high'`, `TTL: 3600`, `timeout: PUSH_TIMEOUT_MS`. The fake sender records these options.

## Data

Migration `20261020000000_f014_web_push` (date prefix may change to match creation date):

- `PushSubscription` table (new): `id`, `userId` (FK `User`), `endpoint` (`VarChar(2048)`, unique), `p256dh` (`VarChar(200)`), `auth` (`VarChar(100)`), `createdAt`. Index `(userId, createdAt)`. Column lengths match Zod maximum lengths.
- `Notification.pushedAt` column (nullable, timestamptz(3)).
- Function `notification_notify_push()` and trigger `Notification_notify_push` after `INSERT` on `Notification`. Trigger calls `pg_notify('push', NEW."id"::text)`.
- Pre-migration `Notification` rows have null `pushedAt`. To avoid resending old notifications, the migration sets `pushedAt = createdAt` for all existing rows.

`docs/en/requirements/2026/10/2026-10-16-data-dictionary.md` already has `PushSubscription` with `endpoint` max 1000. Step 1 updates that line to 2048, adds the `Notification.pushedAt` row, and changes the `Notification` line to `... + (readAt) + (pushedAt) + createdAt`. The sender's `LISTEN` connection sets `application_name` = `monsport-push`. Retention per intake: until the user unsubscribes.

## Build order

| # | Step | Branch | Paths | Tests |
|---|---|---|---|---|
| 1 | Schema, contract, and subscription API | `feat/<issue>-1-push-subscriptions` | `packages/shared/src/push.ts`, `packages/shared/src/push.test.ts`, `packages/shared/src/index.ts`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/20261020000000_f014_web_push/migration.sql`, `apps/api/prisma/migration.test.ts`, `apps/api/src/modules/push/push.controller.ts`, `apps/api/src/modules/push/subscriptions.service.ts`, `apps/api/src/modules/push/push.module.ts`, `apps/api/src/modules/push/push.e2e.test.ts`, `apps/api/src/app.module.ts`, `apps/api/.env.example`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `PROGRESS.md` | Contract tests for `isAllowedPushEndpoint`. AC-1 through AC-5, AC-19 |
| 2 | Sender and CPU configuration | `feat/<issue>-2-push-sender` | `apps/api/package.json`, `pnpm-lock.yaml`, `apps/api/src/modules/push/push-sender.ts`, `apps/api/src/modules/push/push.service.ts`, `apps/api/src/modules/push/push.module.ts`, `apps/api/src/modules/push/sender.e2e.test.ts`, `apps/api/src/modules/database/prisma.service.ts` (only set `max: 6` for the connection pool, Assumption 15), `docs/en/adr/2026/10/2026-10-20-0005-thong-bao-web-push.md`, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`, `PROGRESS.md` | AC-6 through AC-12. After merge, set `--no-cpu-throttling` via the `gcloud` command in Assumption 11 and record in the report |
| 3 | Screen and service worker | `feat/<issue>-3-push-screen` | `apps/web/public/sw.js`, `apps/web/public/manifest.webmanifest`, `apps/web/public/icon-192.png`, `apps/web/public/icon-512.png`, `apps/web/public/apple-touch-icon.png`, `apps/web/index.html`, `apps/web/src/features/notifications/PushToggle.tsx`, `apps/web/src/features/notifications/PushToggle.test.tsx`, `apps/web/src/features/notifications/Notifications.tsx`, `apps/web/src/features/notifications/Notifications.test.tsx`, `apps/web/src/lib/push.ts`, `apps/web/src/app/App.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/app/styles.css`, `apps/web/src/sw.test.ts`, `apps/web/src/pwa.test.ts`, `apps/web/tsconfig.json`, `apps/web/package.json`, `pnpm-lock.yaml`, `PROGRESS.md` | AC-13 through AC-18, AC-20 through AC-22. Verify screen at 390px with screenshot |

Each step updates `PROGRESS.md` when the next step changes. Step 3 rewrites the "Next step" section. The three PNG icon files have a brand-green background with white court lines. The coder generates them with a temporary script and does not commit the script. The two new tests read files with `node:fs`, so step 3 adds `@types/node` to `apps/web` `devDependencies` and `"node"` to `types` in `apps/web/tsconfig.json`.

## Edit boundaries

- May edit: the paths in the Paths column above, plus `docs/en/briefs/2026/10/2026-10-20-F-014-thong-bao-web-push.md`.
- Leave unchanged without approval:
  - `apps/api/src/modules/bookings/*`
  - `apps/api/src/modules/matches/*`
  - `apps/api/src/modules/notifications/*` (the trigger handles emission, so do not modify the notification service)
  - `apps/api/src/modules/auth/*`
  - `packages/shared/src/account.ts` (`PRIVACY_NOTICE`, item 4 of `PROGRESS.md`)
  - `.github/workflows/*`, `Dockerfile`

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| SSRF: server calls an endpoint sent by the user | `PushSubscribeRequest`, `push.service.ts` | Only `https` and hosts in the allowlist. Re-check on send, not only on save. Test AC-4. Reviewer runs skill `rule-review` |
| Personal data: endpoint and subscription keys are tied to a user (BR-20, Law 91/2025) | `PushSubscription` table | User clicks to enable. Delete on unsubscribe or when push service returns 404 or 410. Do not log endpoints. Payload has no phone number. Question on privacy notice content is in Open questions |
| Duplicate send with 2 instances | `push.service.ts` | Claim row with `UPDATE ... WHERE pushedAt IS NULL RETURNING`. Test AC-8 |
| Resending old notifications when migration runs | Migration | Set `pushedAt = createdAt` for existing rows. Test AC-19 |
| Send failure breaks booking or match transaction | `push.service.ts` | Send after commit, catch all errors, set `PUSH_TIMEOUT_MS` timeout. Test AC-9, AC-10 |
| Push delayed past 30 seconds or lost because Cloud Run throttles CPU when idle | Cloud Run config | `--no-cpu-throttling` (Assumption 11, ADR 0005). Set `urgency: 'high'` and `TTL` (Assumption 12). Verify on a real device after deploy |
| `LISTEN` connections exhaust `db-f1-micro` connections | `push.service.ts` | Coder counts connections (Assumption 15) and records in ADR 0005 |
| Previous user's notifications appear on a shared device | Log out | Log out unsubscribes (Assumption 13). Expired session without log out: Assumption 14. Test AC-20, AC-22 |
| VAPID private key leak | Logs, code, commits | Private key lives only in Secret Manager and environment variables. Tests and Reviewer verify no key in code or logs |
| Safari revokes subscription if push shows no notification | `sw.js` | Always call `showNotification` (Assumption 4). Test AC-17 |
| Stale service worker cache after code changes | `sw.js` | `sw.js` caches no assets. Handles only `push` and `notificationclick` |
| Schema change | Migration | This is a schema and personal data change, so the Reviewer round also runs skill `rule-review` for step 1 and step 2 |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Does `PRIVACY_NOTICE` need to mention storing Web Push subscriptions (device endpoints)? Needs review with legal counsel (item 4 of `PROGRESS.md`) | User and legal counsel | Blocks no AC. Brief uses clicking the button as consent |
| Do you accept the cost of `--no-cpu-throttling` (billed by instance uptime rather than only during requests) so pushes arrive within 30 seconds? Brief chooses yes and records ADR 0005. If not, a different brief is needed (sending inside the write request) | User | Blocks no AC. Temporary default: enabled |
| Is the push service host allowlist (Assumption 8) missing any browser your users use (for example, Samsung Browser uses FCM)? | User | Blocks no AC. Add hosts when someone reports a 400 error |

## Done when

- Every AC from AC-1 through AC-24 has a test whose name starts with the corresponding label and passes.
- `pnpm check` passes with no errors.
- Reviewer finishes with no medium or higher findings remaining. Step 1 and step 2 also have a `rule-review` comment.
- After step 3 merges and deploys, a real device receives a Web Push from a test booking request (account name starting with `test-`).
