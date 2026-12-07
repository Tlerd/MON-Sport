---
style: ste80
lang: en
---

# F-028: Queue and host approval to join a match

Status: draft
Source: `docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md` (section W1, BR-49 to BR-52, UC-15). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. Briefs `F-012-vao-roi-tran-va-phong-cho-tuc-thi.md` (join, leave, SSE) and `F-013-thong-bao-trong-app.md` (notifications). Round 1 review by Reviewer on 10/11/2026 (2 high, 6 medium, 3 low) and round 2 (3 medium, 3 low) are fixed in this version.

## Goal

A host opens a "Host duyệt" match, and a match player requests to join. The host approves or rejects each request in the queue, and the match never exceeds its capacity. Verify with API tests and `verify-flow` on web at 390px, 1024px, and 1440px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Mobile app for the queue | Build web first (`ke-hoach-v2.md`). A "Host duyệt" match appears in the app lobby like a regular match. Tapping "Vào trận" sends a request, and the app does not show the "Pending approval" state yet | App brief right after W1 |
| Changing join mode after opening a match | BR-49. Changing it while players are in the queue creates extra states | Waiting for your answer on item 2 of "Open items" in intake V2 |
| Auto-approving players who played with the host | Needs history data, and W5 does not exist yet | After W5 |
| Reserving slots for pending requests | BR-50. The match looks full when it is not full | Not planned |
| Reason when rejecting | Changes schema and notifications | Not planned |
| Notification opening match details directly | `notificationTarget` is in `packages/client`, shared with the app. New notifications open `/lich-cua-toi` like existing notifications | App brief |
| Limiting the number of re-sent requests | `Notification` has no requester column to group notifications. If a requester cancels and re-sends many times, the host receives many notifications | Monitor after the first pilot week |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Host Bình has a "Confirmed" booking without a match | `POST /api/matches` with `joinMode: "APPROVAL"` and `capacity: 4`. Another call does not send `joinMode` | 201. The first match has `joinMode: "APPROVAL"` and `joinedCount: 1`. The second match has `joinMode: "INSTANT"` |
| AC-2 | A "Vào ngay" match 1/4. Match player Lan | `POST /api/matches/:id/join` | Same as V1: 200, Lan gets a slot, `joinedCount: 2`. All existing UC-8 tests still pass |
| AC-3 | An "Open" "Host duyệt" match 1/4. A "Full" "Host duyệt" match 4/4. Lan and Minh do not have a slot | Lan requests to join the "Open" match. Minh requests to join the "Full" match. Then Lan clicks to request again | Both: 200 `MatchDetailView` with `myRequest: "PENDING"`. `joinedCount` does not change (1 and 4). Lan and Minh do not have a slot (BR-50, BR-52). Lan's second request: 200, `requestedAt` does not change, the host does not receive a second notification |
| AC-4 | Lan then Minh are both "Pending approval" in Bình's match | Bình calls `GET /api/matches/:id/requests`. Lan and a stranger call the same path | Bình: 200 and `[Lan, Minh]` ordered by `requestedAt` ascending. Each item has `userId`, `name`, and `phone`. Lan and the stranger: 403. Only the host sees `phone` (BR-20) |
| AC-5 | A "Host duyệt" match 1/4 with Lan "Pending approval". Another match 3/4 with Minh "Pending approval" | Host calls `POST /api/matches/:id/requests/:userId/approve` for each match | Match 1/4: 200, Lan gets a slot, `joinedCount: 2`, status "Open". Match 3/4: 200, Minh gets a slot, `joinedCount: 4`, status "Full" (BR-15) |
| AC-6 | A "Full" match 4/4 with Minh "Pending approval" | Host approves Minh. Then one player leaves the match, and host approves Minh again | 1st call: 409 "Trận đã đủ người", Minh stays "Pending approval". 2nd call: 200, Minh gets a slot (BR-50, BR-52) |
| AC-7 | A match 3/4 with both Lan and Minh "Pending approval" | Host sends two approve commands at the same time | Exactly one command returns 200, the other returns 409 "Trận đã đủ người". `joinedCount` is 4. The match never exceeds `capacity` (BR-15, BR-50) |
| AC-8 | Lan is "Pending approval" | Host rejects Lan. Then Lan calls `POST .../join` again | Reject: 200, Lan's request becomes "Rejected". Lan re-sends: 409 "Host đã từ chối yêu cầu của bạn" (BR-51) |
| AC-9 | Lan is "Pending approval" | Lan calls `POST /api/matches/:id/leave`. Then Lan calls `POST .../join` again | Cancel: 200 and Lan's `PENDING` row is deleted. Re-send: 200 with `myRequest: "PENDING"` and `requestedAt` is the re-send time |
| AC-10 | Lan is "Pending approval" in match A (cancelled by host) and in match B (past start time) | Host approves Lan in A then B. Host calls `GET .../requests`. Lan opens details | Approve: 409 "Yêu cầu này đã hết hạn" in both. Request list: 200 `[]`. Lan's details have `myRequest: null`. Lan does not have a slot (BR-52) |
| AC-11 | Lan sends a request to Bình's match | Lan requests to join. Bình approves. Lan requests another match. Bình rejects | Bình receives notification `MATCH_JOIN_REQUESTED` for each request. Lan receives `MATCH_JOIN_APPROVED` then `MATCH_JOIN_REJECTED`. Web Push uses the F-014 path |
| AC-12 | Web lobby has a "Vào ngay" match and a "Host duyệt" match | User opens the lobby and details of each match | The "Host duyệt" match has label "Host duyệt" and button "Xin vào". The "Vào ngay" match keeps button "Vào trận". After requesting: "Đã gửi yêu cầu. Chờ host duyệt" and button "Hủy yêu cầu" |
| AC-13 | Bình opens details of his "Host duyệt" match. Lan requests to join from another device | Lan sends a request | Within 2 seconds, Bình sees section "Hàng chờ (1)" with Lan, button "Duyệt", and button "Từ chối". Server sends a `lobby` event for the match as soon as the request is written, and the screen reloads details on receiving that event. Clicking "Duyệt" gives Lan a slot and the queue drops to 0 |
| AC-14 | Screen width 390px | Open the lobby and the queue | Page does not scroll horizontally. Buttons are at least 44px high |
| AC-15 | Lan is "Pending approval" in Bình's match | Bình approves Lan and cancels the match at the same time | Result is one of two: approve 200 then match "Cancelled", or approve 409 "Yêu cầu này đã hết hạn". No 5xx error and no `BUSY`. Match is "Cancelled" |
| AC-16 | User Minh only has `PENDING` or `REJECTED` rows this week. User Hà sent a request then cancelled | Admin calls `GET /api/admin/stats` | Minh and Hà are not counted as active users (UC-13). Users who joined a match then left still count |
| AC-17 | Host Bình opens the "Mở trận" form on "Booking của tôi" | Bình views the form, then selects "Host duyệt" and submits | Form has options "Vào ngay" (pre-selected) and "Host duyệt". App sends `joinMode: "APPROVAL"`. New match has label "Host duyệt" |

## Contract

The contract is in `packages/shared/src/match.ts` and `packages/shared/src/notification.ts`. All new view fields are `optional`. Existing object literals in web, client, and mobile still pass type-checking. The server always sends those fields.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `JoinMode` | new | — | `z.enum(['INSTANT', 'APPROVAL'])` |
| `MatchPlayerStatus` | add values | — | `ACTIVE`, `LEFT`, `PENDING`, `REJECTED` |
| `CreateMatchRequest` | add field | `joinMode` (optional. Absent means `INSTANT`, and the server sets this value. Do not use `.default()`, because the inferred type breaks existing call sites) | 400 `matchErrorMessage` |
| `MatchView` | add field | — | `joinMode` (optional. Absent means `INSTANT`) |
| `MatchDetailView` | add fields | — | `myRequest`: `PENDING`, `REJECTED`, or `null` (optional) · `pendingCount` only present when viewer is host (optional) |
| `POST /api/matches/:id/join` | change | — | Always 200 `MatchDetailView`. `APPROVAL` match: `myRequest: "PENDING"` and requester does not have a slot. Errors: 409 "Host đã từ chối yêu cầu của bạn" · 409 `ALREADY_IN_MATCH_MESSAGE` · 409 `NOT_JOINABLE_MESSAGE`. "Full" `INSTANT` match: 409 `MATCH_FULL_MESSAGE` as in V1 |
| `POST /api/matches/:id/leave` | change | — | "Pending approval" player: 200 and `PENDING` row is deleted. Otherwise as in V1 |
| `GET /api/matches/:id/requests` | new | — | 200 `[{ userId, name, phone, requestedAt }]` ordered by `requestedAt` ascending, non-expired requests only · 403 when not host |
| `POST /api/matches/:id/requests/:userId/approve` | new | — | 200 `MatchDetailView` · 403 · 404 · 409 "Trận đã đủ người" · 409 "Yêu cầu này đã hết hạn" · 409 "Yêu cầu này không còn chờ duyệt" |
| `POST /api/matches/:id/requests/:userId/reject` | new | — | 200 `MatchDetailView` · 403 · 404 · 409 "Yêu cầu này đã hết hạn" · 409 "Yêu cầu này không còn chờ duyệt" |
| `NotificationType` | add values | — | `MATCH_JOIN_REQUESTED`, `MATCH_JOIN_APPROVED`, `MATCH_JOIN_REJECTED` |

New message constants in `match.ts`: `JOIN_REJECTED_MESSAGE`, `REQUEST_EXPIRED_MESSAGE`, `REQUEST_NOT_PENDING_MESSAGE`.

Join is idempotent. A player who is already `PENDING` calling again receives 200 with `myRequest: "PENDING"`. `joinedAt` does not change and there is no second notification.

Step 1 adds three cases to `formatNotificationContent` (`notification.ts`), otherwise `tsc` reports a missing branch. Text (`{venue}`, `{court}`, and `{slot}` as in existing cases):

| Type | Title | Body |
|---|---|---|
| `MATCH_JOIN_REQUESTED` | Có người xin vào trận | Có người xin vào trận của bạn tại `{venue}` - `{court}` khung `{slot}` |
| `MATCH_JOIN_APPROVED` | Bạn đã được vào trận | Host đã duyệt yêu cầu vào trận tại `{venue}` - `{court}` khung `{slot}` |
| `MATCH_JOIN_REJECTED` | Yêu cầu vào trận bị từ chối | Host đã từ chối yêu cầu vào trận tại `{venue}` - `{court}` khung `{slot}` |

`requestedAt` comes from `MatchPlayer.joinedAt`. For a `PENDING` row, `joinedAt` is the latest request time. Public lobby list and `joined` have no viewer, so they do not have `myRequest` and `pendingCount`.

## Data

| Table | Change | Migration step |
|---|---|---|
| `Match` | Add `joinMode` column of enum `JoinMode`, `NOT NULL`, default `INSTANT` | expand. Old matches receive `INSTANT` |
| `MatchPlayer` | Add values `PENDING` and `REJECTED` to enum `MatchPlayerStatus`. `joinedCount` counts `ACTIVE` only. Cancelling a request deletes the `PENDING` row, so `LEFT` only means the player joined and then left. Re-sending after `LEFT` updates the old row. Approving sets `status` to `ACTIVE` and `joinedAt` to the approval time | expand |
| `Notification` | Add three values to enum `NotificationType` | expand |

One migration adds the enums and the column. Do not use new enum values in the same migration, because `ALTER TYPE ... ADD VALUE` does not allow using new values in the same transaction. Do not add a trigger. When writing, cancelling, or handling a request, the service calls `pg_notify('lobby', <matchId>)` in the same transaction. The existing `lobby` event (F-012, ADR 0004) only receives the match id, so details and the request list are reloaded via API.

Step 1 also updates `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `MatchPlayer.joinedAt` is the latest join time, or the latest request time when `status` is `PENDING`.

## Lock order

Every operation that changes a match or a request follows the exact lock order of `notifications.service.ts` (Venue, Court, Booking, Match, MatchPlayer, Notification). The operations are join, leave, approve, reject, and cancel request:

1. `lockVenueOf` (Venue `FOR SHARE`).
2. `Court FOR UPDATE`.
3. `expireBookings` and `finishPastMatches`.
4. `Match FOR UPDATE`.
5. Read `MatchPlayer`, then write.

Notifications are created in the same transaction.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract and schema | `packages/shared/src/match.ts`, `packages/shared/src/match.test.ts`, `packages/shared/src/notification.ts`, `packages/shared/src/notification.test.ts`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-use-cases.md` | AC-1 (contract), AC-11 (notification types) |
| 2 | Server: create match, request to join, cancel request, request list | `apps/api/src/modules/matches/`, `apps/api/src/modules/admin/stats.service.ts`, `apps/api/src/modules/admin/` (stats tests) | AC-1 to AC-4, AC-9, AC-10, AC-16 |
| 3 | Server: approve, reject, notifications | `apps/api/src/modules/matches/`, `apps/api/src/modules/notifications/`, `apps/api/src/modules/push/` | AC-5 to AC-8, AC-11, AC-15 |
| 4 | Screen | `apps/web/src/features/matches/`, `apps/web/src/features/bookings/MyBookings.tsx`, `apps/web/src/features/bookings/MyBookings.test.tsx`, `apps/web/src/features/notifications/`, `.agents/skills/verify-flow/` | AC-12 to AC-14, AC-17 |

## Edit boundaries

- May edit: the paths in "Build order", in their corresponding steps.
- Leave unchanged without approval: `apps/mobile/`, `packages/client/`, `apps/api/src/modules/bookings/`, `apps/api/src/modules/finance/`, existing migrations, `DESIGN.md`, `REVIEW.md`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: two approve commands at the same time for the last slot, and approve at the same time as cancelling the match | Steps 2 and 3, `matches.service.ts` | Lock order from section "Lock order". Tests AC-7 and AC-15. Review in a fresh session with the strongest model and skill `rule-review` |
| Schema: adding enum values and a column with a default | Step 1 | Expand only. Test migrating on a database with old matches. Review in a fresh session |
| Personal data: host sees requester's phone number | Step 2, `GET .../requests` | BR-20. Test AC-4 checks 403 for others. Review in a fresh session |
| Admin stats change meaning: `PENDING` and `REJECTED` rows | Step 2, `stats.service.ts` | Filter by status. Test AC-16 |
| Regression: V1 "Vào ngay" flow, and mobile app | Step 2 | AC-2, existing UC-8 tests, and `optional` new fields |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Can a host change the join mode after opening a match? Default: no (BR-49) | You | none |
| Does a "Host duyệt" match auto-approve players who played with the host before? Default: no | You | none |
| Does the app lobby hide "Host duyệt" matches until the app brief? Default: do not hide | You | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
