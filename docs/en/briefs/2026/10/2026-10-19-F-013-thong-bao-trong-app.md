---
style: ste80
lang: en
---

# F-013: In-app notifications

Status: accepted
Source:

- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`:
  - UC-14: "All groups: Receive instant notifications (M3 proposal)".
  - UC-14 event table:
    - New booking request → Venue owner.
    - Request is confirmed or rejected → Booker.
    - Match is cancelled → Everyone in the match.
  - "Assumptions" section: "The app has an in-app notification list, together with Web Push", "Launch order: UC-1, UC-10, UC-11 → UC-2 to UC-6 → UC-7 to UC-9 → UC-14 → UC-12, UC-13".
  - "Trạng thái của trận" section: "If a booking is rejected or expires, the match is automatically cancelled. Everyone in the match receives the notification Court was not confirmed, match cancelled. If the host cancels the match, the booking is also cancelled, and everyone in the match receives a notification".
- `docs/en/requirements/2026/10/2026-10-16-use-cases.md`: UC-14 (Send notification), UC-3 step 4, UC-4 step 4 and 4.1, UC-6, UC-9.
- `docs/en/requirements/2026/10/2026-10-16-business-rules.md`: BR-8, BR-16, BR-17, BR-20, BR-23, BR-27.
- `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `Notification` table (`id + userId + type + bookingId + (matchId) + (readAt) + createdAt`), enum `NotificationType` (`BOOKING_REQUESTED`, `BOOKING_CONFIRMED`, `BOOKING_REJECTED`, `MATCH_CANCELLED`).
- `docs/en/requirements/2026/10/2026-10-16-models.md`: Figure 3 (use case UC-14), Figure 6 (`Notification` entity relationship), CRUD matrix (UC-3 creates, UC-4 creates, UC-6 creates, UC-9 creates, UC-14 reads).

## Goal

Venue owners and users receive and can view an in-app notification list when there is a new booking request, when a booking is confirmed or rejected, and when a match is cancelled. Verified by the unread notification count on the header bar and the content of each notification.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Web Push via Service Worker (PushSubscription, VAPID) | Requires separate VAPID key and Service Worker configuration; split to keep the pull request under 400 lines | F-014 (Web Push notifications) |
| Notification when a booking expires automatically (`EXPIRED`) due to lazy check | The intake UC-14 table only specifies notifications for a new request, when a request is confirmed or rejected, and when a match is cancelled. Lazy expiry runs on read queries; avoid unintended write side-effects | When the system has a scheduler or background job |
| Notification when someone joins or leaves a match | Intake UC-14 only specifies 3 events (new request, confirmed/rejected, match cancelled) | When the intake requires it |
| Notification via SMS, Zalo, or Email | The intake explicitly marks this out of scope for the first version | Future version |
| Deleting notifications | The intake and Data Dictionary only specify marking as read (`readAt`), not deleting | When requested |
| Pushing instant notifications via SSE or WebSocket | This slice loads notifications when opening the app or clicking the notification bell; SSE for notifications will be considered later if needed | When requested |

## Acceptance criteria

Shared data: each test recreates this data before running.

- Admin (`0900000000`).
- Venue owner "Bình" (`0912345678`) manages "Cầu lông A" with "Sân 1" (`BADMINTON`).
- Users "An" (`0901234567`), "Chi" (`0901234568`), "Em" (`0901234569`), "Hà" (`0901234570`).
- All times below are on 20/11/2026 `Asia/Ho_Chi_Minh`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | An is logged in. Bình has no notifications | An sends a request to book "Sân 1" for the 20:00–21:00 slot (`POST /api/bookings`) | Request succeeds (201). The `Notification` table has exactly 1 row: `userId` is Bình, `type` = `BOOKING_REQUESTED`, `bookingId` is the newly created booking, `matchId` = null, `readAt` = null |
| AC-2 | An's booking B is `PENDING`. An has no notifications | Bình calls `POST /api/owner/bookings/<B>/confirm` | Request succeeds (200). The `Notification` table has 1 more row: `userId` is An, `type` = `BOOKING_CONFIRMED`, `bookingId` = B, `matchId` = null, `readAt` = null |
| AC-3 | An's booking B is `PENDING`. An has no notifications | Bình calls `POST /api/owner/bookings/<B>/reject` | Request succeeds (200). The `Notification` table has 1 more row: `userId` is An, `type` = `BOOKING_REJECTED`, `bookingId` = B, `matchId` = null, `readAt` = null |
| AC-4 | An's match T is open on booking B, with 3 `ACTIVE` players (An is host, Chi and Em are joiners) | An cancels the match (`POST /api/matches/<T>/cancel`) | Request succeeds (200). The `Notification` table creates exactly 3 new rows all with `type` = `MATCH_CANCELLED`, `bookingId` = B, `matchId` = T: 1 row for An, 1 row for Chi, 1 row for Em |
| AC-5 | An's match T is open on `PENDING` booking B, with An and Chi `ACTIVE` | Bình rejects booking B (`POST /api/owner/bookings/<B>/reject`) | The `Notification` table has: 1 `BOOKING_REJECTED` row for An (from the booking), and 2 `MATCH_CANCELLED` rows (1 for An, 1 for Chi from the match cancelled per BR-16) |
| AC-6 | An's match T is open on booking B, with An and Chi `ACTIVE`. Hà joined and then left the match (`LEFT`) | An cancels booking B (`POST /api/bookings/<B>/cancel`) | Match T is automatically cancelled. The `Notification` table has exactly 2 `MATCH_CANCELLED` rows: 1 for An, 1 for Chi. Hà does not receive a notification because Hà is no longer `ACTIVE` |
| AC-7 | Bình has 2 notifications (1 unread of type `BOOKING_REQUESTED` for a booking 20:00–21:00 on 20/11/2026, 1 read at 09:00). An has 1 unread notification | Bình calls `GET /api/notifications`. An calls `GET /api/notifications`. An unauthenticated guest calls it | Bình receives 200 `{ unreadCount: 1, items: [...] }` containing Bình's exact 2 notifications ordered by `createdAt` descending. The unread notification has `title`: "Yêu cầu đặt sân mới", `message`: "Có yêu cầu đặt sân tại Cầu lông A - Sân 1 khung 20:00 - 21:00 ngày 20/11/2026.", `venueName`: "Cầu lông A", `courtName`: "Sân 1". An receives 200 `{ unreadCount: 1, items: [...] }` containing only An's notification. The unauthenticated guest receives 401 |
| AC-8 | An has unread notification N (`readAt` = null). Bình has unread notification N2 | An calls `POST /api/notifications/<N>/read`. An calls it again. An calls `POST /api/notifications/<N2>/read`. An calls a non-existent UUID | 1st call: An receives 200 `{ id: N, readAt: "<timestamp>" }`, DB updates `readAt`. 2nd call: An receives 200 keeping the same `readAt`. When calling N2 (belonging to Bình): An receives 404 "Không tìm thấy thông báo". Non-existent UUID receives 404. Unauthenticated guest receives 401 |
| AC-9 | Bình has 3 unread notifications | Bình calls `POST /api/notifications/read-all` | Bình receives 200 `{ count: 3 }`. All of Bình's notifications have `readAt` non-null. Calling `GET /api/notifications` returns `unreadCount: 0` |
| AC-10 | Web: Bình is logged in with role `OWNER`. API returns 2 notifications (1 unread) | Bình views the navigation bar and clicks the notification bell | The navigation bar shows a bell icon with badge "1". Clicking the bell opens the "Thông báo" panel showing the notification list. Clicking the unread notification: web calls `POST /api/notifications/<id>/read` and the badge drops to 0. There is a "Đánh dấu tất cả đã đọc" button that calls `POST /api/notifications/read-all` |
| AC-11 | Web: An is logged in with role `USER`. API returns an empty list | An clicks the notification bell | Web shows the message "Chưa có thông báo nào" |

## Contract

File `packages/shared/src/notification.ts`:

- Enum `NotificationType`: `'BOOKING_REQUESTED' | 'BOOKING_CONFIRMED' | 'BOOKING_REJECTED' | 'MATCH_CANCELLED'`.
- Schema `NotificationItemView`:
  ```ts
  id: string (uuid)
  type: NotificationType
  bookingId: string (uuid)
  matchId: string | null (uuid)
  readAt: string | null (ISO timestamp)
  createdAt: string (ISO timestamp)
  title: string
  message: string
  venueName: string
  courtName: string
  startAt: string (ISO timestamp)
  endAt: string (ISO timestamp)
  ```
- Schema `NotificationsListResponse`:
  ```ts
  unreadCount: number
  items: NotificationItemView[]
  ```
- Schema `NotificationReadResponse`:
  ```ts
  id: string (uuid)
  readAt: string (ISO timestamp)
  ```
- Schema `NotificationReadAllResponse`:
  ```ts
  count: number
  ```

Title and message formatting rules (time in `Asia/Ho_Chi_Minh`, BR-27):
- Time string `{slotTime}` has format: `HH:mm - HH:mm ngày DD/MM/YYYY` (for example `20:00 - 21:00 ngày 20/11/2026`).
- `BOOKING_REQUESTED`:
  - `title`: `"Yêu cầu đặt sân mới"`
  - `message`: `"Có yêu cầu đặt sân tại {venueName} - {courtName} khung {slotTime}."`
- `BOOKING_CONFIRMED`:
  - `title`: `"Yêu cầu đặt sân đã được xác nhận"`
  - `message`: `"Chủ sân đã xác nhận yêu cầu đặt sân tại {venueName} - {courtName} khung {slotTime}."`
- `BOOKING_REJECTED`:
  - `title`: `"Yêu cầu đặt sân bị từ chối"`
  - `message`: `"Chủ sân đã từ chối yêu cầu đặt sân tại {venueName} - {courtName} khung {slotTime}."`
- `MATCH_CANCELLED`:
  - `title`: `"Trận đấu đã bị hủy"`
  - `message`: `"Trận đấu tại {venueName} - {courtName} khung {slotTime} đã bị hủy."`

## Data

`Notification` table per `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`:

```sql
CREATE TYPE "NotificationType" AS ENUM (
  'BOOKING_REQUESTED',
  'BOOKING_CONFIRMED',
  'BOOKING_REJECTED',
  'MATCH_CANCELLED'
);

CREATE TABLE "Notification" (
  "id" UUID NOT NULL DEFAULT gen_random_uuid(),
  "userId" UUID NOT NULL,
  "type" "NotificationType" NOT NULL,
  "bookingId" UUID NOT NULL,
  "matchId" UUID,
  "readAt" TIMESTAMPTZ(3),
  "createdAt" TIMESTAMPTZ(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,

  CONSTRAINT "Notification_pkey" PRIMARY KEY ("id"),
  CONSTRAINT "Notification_userId_fkey" FOREIGN KEY ("userId") REFERENCES "User"("id") ON DELETE RESTRICT ON UPDATE CASCADE,
  CONSTRAINT "Notification_bookingId_fkey" FOREIGN KEY ("bookingId") REFERENCES "Booking"("id") ON DELETE RESTRICT ON UPDATE CASCADE,
  CONSTRAINT "Notification_matchId_fkey" FOREIGN KEY ("matchId") REFERENCES "Match"("id") ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE INDEX "Notification_userId_createdAt_idx" ON "Notification"("userId", "createdAt" DESC);
CREATE INDEX "Notification_userId_readAt_idx" ON "Notification"("userId", "readAt");
```

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract and schema | `packages/shared/src/notification.ts`, `packages/shared/src/notification.test.ts`, `packages/shared/src/index.ts`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/*_f013_notifications/migration.sql`, `apps/api/prisma/migration.test.ts`, `PROGRESS.md` | Schema test, migration test, contract test |
| 2 | Server: Notifications module and event triggers | `apps/api/src/modules/notifications/*`, `apps/api/src/modules/bookings/bookings.service.ts`, `apps/api/src/modules/bookings/bookings.module.ts`, `apps/api/src/modules/bookings/bookings.service.test.ts`, `apps/api/src/modules/matches/matches.service.ts`, `apps/api/src/modules/matches/matches.module.ts`, `apps/api/src/app.module.ts`, `apps/api/src/modules/notifications/notifications.e2e.test.ts`, `PROGRESS.md` | AC-1 to AC-9 e2e tests |
| 3 | Screen: Notification bell, list drawer and read actions | `apps/web/src/features/notifications/*`, `apps/web/src/app/App.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-10, AC-11 component tests |

## Edit boundaries

- May edit:
  - `packages/shared/src/notification.ts`, `packages/shared/src/notification.test.ts`, `packages/shared/src/index.ts`
  - `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/*`
  - `apps/api/prisma/migration.test.ts`
  - `apps/api/src/modules/notifications/*`
  - `apps/api/src/modules/bookings/bookings.service.ts`, `apps/api/src/modules/bookings/bookings.module.ts`, `apps/api/src/modules/bookings/bookings.service.test.ts`
  - `apps/api/src/modules/matches/matches.service.ts`, `apps/api/src/modules/matches/matches.module.ts`
  - `apps/api/src/app.module.ts`
  - `apps/web/src/features/notifications/*`
  - `apps/web/src/app/App.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/app/styles.css`
  - `docs/en/briefs/2026/10/2026-10-19-F-013-thong-bao-trong-app.md`
  - `PROGRESS.md`
- Leave unchanged without approval:
  - Authentication logic, password hashing, and throttle logic
  - Court search and pricing logic
  - Existing business rules tests (AC-1 to AC-21 of F-002, AC-1 to AC-16 of F-011, AC-1 to AC-16 of F-012)

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Schema: new `Notification` table and `NotificationType` enum | Step 1 (`schema.prisma`, migration) | Reviewer subagent and `rule-review` check table structure, foreign keys, indexes, and backward compatibility |
| Concurrency / Transaction: creating notifications must not cause a deadlock or leave orphan notifications when the main transaction rolls back | Step 2 (`bookings.service.ts`, `matches.service.ts`) | In-app notifications MUST be created in the same database transaction (`tx`) as the booking or match creation or status-change operation, right when the operation succeeds (`count > 0` or equivalent). Follow the exact lock order: `Venue` (FOR SHARE) -> `Court` (FOR UPDATE) -> `Booking` -> `Match` -> `MatchPlayer` -> `Notification`. Never run outside the transaction or after commit |
| Security / Authorization: users can only read and update their own notifications | Step 2 (`notifications.controller.ts`) | `userId` taken from auth session / token is matched against `Notification.userId` on every query and update; AC-8 test verifies 404 when accessing another user's notification |

## Open questions

No open questions block building the feature.

## Done when

- Every AC from AC-1 to AC-11 has a corresponding test with the label in its name.
- The `pnpm check` command passes.
- Reviewer subagent and skill `rule-review` approve with no medium or higher findings.
