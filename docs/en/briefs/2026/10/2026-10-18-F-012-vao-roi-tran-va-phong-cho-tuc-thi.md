---
style: ste80
lang: en
---

# F-012: Join match, leave match, and real-time lobby

Status: accepted
Source:

- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`:
  - UC-8: "View lobby, filter by sport and date, view match details, join match, leave match, view matches I joined".
  - Section "UC-7, UC-8: lobby" (steps 4–5: lobby auto-updates within 2 seconds), section "Match status" (Open, Full), section "Real-time" (Server-Sent Events), section Quality "Real-time lobby".
  - Acceptance UC-8: "The 4th person clicks join match and the match changes to Full. One person leaves and the match returns to Open. Two people click the last slot at the same time and one receives 'Trận đã đủ người'", and "Device B with the lobby open sees the new match within 2 seconds without reloading the page".
  - Assumptions: "Host takes 1 slot in the match", "A match player can leave the match until kick-off time".
- `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-8 (8.0 steps 3–5, 8.1, 8.2, 8.0.E1, 8.1.E1).
- `docs/en/requirements/2026/10/2026-10-16-business-rules.md` BR-8, BR-15, BR-16, BR-18, BR-19, BR-20, BR-22.
- `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `Match.joinedCount`, `MatchPlayer` ("Rejoining updates the existing row").
- `docs/en/requirements/2026/10/2026-10-16-models.md`: Figure 5 (lobby stream via SSE), Figure 8 (`OPEN` ⇄ `FULL`).
- Brief `F-011-mo-tran-phong-cho-va-huy-tran.md`: non-goal "A match player clicks join match, leave match…" and "Lobby auto-updates within 2 seconds via SSE".

## Goal

Users can join and leave a match in the lobby, view match details and the matches they joined, and the lobby auto-updates when a match changes. Verify with the intake example: the 4th person joins a 4-slot match and the match changes to "Full", one person leaves and the match returns to "Open", and device B sees the new match within 2 seconds.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Web Push notifications and in-app notifications when someone joins, leaves, or a match is cancelled (UC-14) | UC-14 comes after UC-8 in the intake launch order | Brief for UC-14 |
| Host inviting people or approving players into the match | Intake: "Host does not approve" (UC-8) | Not planned |
| Host kicking a player out of the match | Intake does not have this action | When requested |
| Host leaving their own match | Host takes 1 slot (BR-14). If the host wants to stop, cancel the match (UC-9, F-011) | Not planned |
| Lobby automatically removing a match at start time without an event | There is no change on the `Match` row at that time. The next reload filters that match out (F-011) | When requested |
| Venue owner request list auto-updating via SSE | Intake mentions it, but that is UC-4. This slice only builds the lobby | Separate brief for real-time UC-4 |
| Collecting payment per slot in the app | Intake, Out of scope | Future version |

## Acceptance criteria

Shared data: each test recreates this data before running, like `apps/api/src/modules/matches/matches.e2e.test.ts`.

- Admin (`0900000000`).
- Venue owner "Bình" (`0912345678`) manages "Cầu lông A" (address "10 Nguyễn Huệ", phone `0911111111`, opens 06:00, closes 23:00) with "Sân 1" (`BADMINTON`).
- Users "An" (`0901234567`), "Chi" (`0901234568`), "Em" (`0901234569`), "Giang" (`0901234570`), "Hà" (`0901234571`).
- Now is 20/11/2026 10:00 `Asia/Ho_Chi_Minh`, unless a row states another time. All times below are on 20/11/2026.
- "Match T" is a match An opened on a "Pending confirmation" booking 20:00–21:00 on "Sân 1", `capacity` = 4, `pricePerSlot` = 50000.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Match T has 1 person (An) | Chi calls `POST /api/matches/<T>/join` | 200 `MatchDetailView`: `joinedCount` = 2, `status` = `OPEN`, `viewerRole` = `PLAYER`, `players` = An then Chi. Table `MatchPlayer` has Chi's row with `status` = `ACTIVE`, `joinedAt` = 10:00, `leftAt` = null |
| AC-2 | Match T has An and Chi | Em joins, then Giang joins, then Hà joins | Em and Giang receive 200. After Giang, `joinedCount` = 4 and `status` = `FULL` (BR-15). `GET /api/matches` no longer includes Match T. Hà receives 409 "Trận đã đủ người" (8.0.E1), and the number of `ACTIVE` rows remains 4 |
| AC-3 | Match T is full (An, Chi, Em, Giang) | Giang calls `POST /api/matches/<T>/leave` at 10:00. Then Hà joins. Then Hà leaves at 10:05 and rejoins at 10:10 | Giang receives 200: `joinedCount` = 3, `status` = `OPEN` (BR-15). Giang's row has `status` = `LEFT`, `leftAt` = 10:00. `GET /api/matches` includes Match T again. Hà can join (`FULL`). After Hà rejoins, the table still has exactly 1 row for Hà, with `status` = `ACTIVE`, `joinedAt` = 10:10, `leftAt` = null |
| AC-4 | A match An opened on a "Confirmed" booking 18:00–19:00, `capacity` = 2. Test creates 10 more users `test-khach-1` to `test-khach-10` | Those 10 users call join match at the same time | No request receives 500. Exactly 1 request receives 200. 9 requests receive 409 "Trận đã đủ người". The match has `joinedCount` = 2, `status` = `FULL`, and exactly 2 `ACTIVE` rows |
| AC-5 | Match T has An and Chi. An also has: a cancelled match (`CANCELLED`), a match on a "Confirmed" booking 09:00–10:30 (already started, still `OPEN`), and a match on a "Pending confirmation" booking with confirmation deadline 09:30 that DB still records as `PENDING` | An joins Match T. Chi joins Match T again. Em joins each of the remaining matches. Em joins a non-existent UUID and `abc`. Bình, admin, and an unauthenticated request call join Match T | An and Chi receive 409 "Bạn đã ở trong trận này". The three remaining matches receive 409 "Trận này không vào được nữa". The expired match transitions to `CANCELLED` and its booking to `EXPIRED` (BR-8, BR-16). Non-existent UUID receives 404 "Không tìm thấy trận". `abc` receives 400 "Dữ liệu không hợp lệ". Bình 403, admin 403, no cookie 401. `joinedCount` of the matches does not change |
| AC-6 | Match T has An, Chi, Em. Another match on a "Confirmed" booking 10:30–11:30 has An (host) and Giang. A cancelled match has Hà `ACTIVE` | An leaves Match T. Hà leaves Match T. At 10:29:59.999, Giang leaves and rejoins the 10:30 match. At 10:30:00.000, Giang leaves that match. Hà leaves the cancelled match. Chi leaves a non-existent UUID. Bình and admin call leave Match T | An receives 409 "Host không rời trận được. Hãy hủy trận". Hà (Match T) receives 409 "Bạn không ở trong trận này". Giang leaving at 10:29:59.999 receives 200. Giang leaving at 10:30:00.000 receives 409 "Đã tới giờ bắt đầu, không rời trận được nữa" (BR-18, 8.1.E1). Hà (cancelled match) receives 409 "Trận này không rời được nữa". Non-existent UUID receives 404. Bình 403, admin 403 |
| AC-7 | Match T has An, Chi (joined 10:00), Em (joined 10:01). Giang joined then left | Chi calls `GET /api/matches/<T>`. An calls again. Hà calls again. Unauthenticated guest and Bình call again. Chi calls a non-existent UUID | Chi receives 200 with `viewerRole` = `PLAYER`, `players` = An, Chi, Em ordered by `joinedAt` ascending (host first), without Giang, and all `phone` are null (BR-20). An receives `viewerRole` = `HOST` and `phone` of An, Chi, Em are `0901234567`, `0901234568`, `0901234569` (BR-20). Hà receives `viewerRole` = `NONE` and all `phone` are null. No cookie 401, Bình 403. Non-existent UUID 404 "Không tìm thấy trận" |
| AC-8 | Chi is `ACTIVE` in Match T (20:00), in a cancelled match (19:00), and in a match on a "Confirmed" booking 10:30–11:30. Chi left an 18:00 match | At 11:31, Chi calls `GET /api/matches/joined` | 200 with exactly 3 matches ordered by `startAt` descending: Match T (`OPEN`), 19:00 match (`CANCELLED`), 10:30 match (`FINISHED`, BR-19). 18:00 match is not included. No item has a phone number. Bình 403, no cookie 401 |
| AC-9 | Two API instances (A and B) running on the same database. A client connects to `GET /api/matches/stream` on B, without cookie | An opens a match on A. Chi joins the match on A. An cancels the match on A | Response has `Content-Type: text/event-stream`. Client receives three `match` events with `data` = `{"id":"<match id>"}`, each event within 2 seconds after A's response (Acceptance UC-8) |
| AC-10 | Match T has An and Chi, `capacity` = 4 | At the same time: An cancels the match, Chi leaves, Em, Giang, and Hà join | No request receives 500. In the end, `joinedCount` equals the number of `ACTIVE` rows of the match. If the match is `CANCELLED`, the booking is `CANCELLED`. Each rejected join request receives 409 "Trận này không vào được nữa" or "Trận đã đủ người" |
| AC-11 | Web: Chi logs in with role `USER`. Mock API returns lobby with Match T (2/4 slots, host "An") | Chi clicks "Xem chi tiết" on Match T, then "Vào trận", then "Rời trận". The second time, API returns 409 "Trận đã đủ người" when clicking "Vào trận" | Details show court, time, host, "Còn 2 suất trống", "50.000đ/suất", and player names. Web calls `GET /api/matches/<T>`, then `POST /api/matches/<T>/join` and shows the "Rời trận" button, then `POST /api/matches/<T>/leave` and shows the "Vào trận" button again. On 409, the `role="alert"` region shows "Trận đã đủ người". When `viewerRole` = `HOST`, each player has a `tel:` link and there is no "Rời trận" button. Unauthenticated guest clicking "Xem chi tiết" sees "Đăng nhập để vào trận" and web does not call `GET /api/matches/<T>` |
| AC-12 | Web: lobby is open with filter `sport=BADMINTON` | Server sends a `match` event via `EventSource('/api/matches/stream')`. Then the component is unmounted | Web calls `GET /api/matches?sport=BADMINTON` once after the event. On unmount, web closes `EventSource` |
| AC-13 | Web: An logs in with role `USER`. `GET /api/matches/joined` returns two matches: one `OPEN`, one `CANCELLED` | An opens the app | Section "Trận đã vào" shows two rows with venue · court, date, time, labels "Trận đang mở" and "Trận đã hủy", and slot count (`2/4 suất`). Empty list shows "Bạn chưa vào trận nào". Guests, venue owners, and admins do not see this section |
| AC-14 | F-012 migration has run. A `pg` client runs `LISTEN lobby` | SQL statement inserts a `Match` row, then updates `joinedCount` of that row | Client receives two notifications on channel `lobby`, each notification has payload as the row's `id` |

## Contract

Zod in `packages/shared/src/match.ts` is the single source of truth.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `MatchViewerRole` | new | — | `z.enum(['HOST', 'PLAYER', 'NONE'])` |
| `MatchPlayerView` | new | — | `{ userId: z.uuid(), name: z.string(), phone: Phone.nullable(), joinedAt: Instant }` |
| `MatchDetailView` | new | — | `MatchView.extend({ players: z.array(MatchPlayerView), viewerRole: MatchViewerRole })`. `phone` is non-null only when `viewerRole` = `HOST` (BR-20) |
| Error messages | new | — | `MATCH_FULL_MESSAGE` = "Trận đã đủ người", `ALREADY_IN_MATCH_MESSAGE` = "Bạn đã ở trong trận này", `NOT_JOINABLE_MESSAGE` = "Trận này không vào được nữa", `HOST_CANNOT_LEAVE_MESSAGE` = "Host không rời trận được. Hãy hủy trận", `NOT_IN_MATCH_MESSAGE` = "Bạn không ở trong trận này", `LEAVE_STARTED_MESSAGE` = "Đã tới giờ bắt đầu, không rời trận được nữa", `NOT_LEAVABLE_MESSAGE` = "Trận này không rời được nữa" |
| `GET /api/matches/stream` | new, public | — | 200 `text/event-stream`. `match` event with `data` = `{"id":"<uuid>"}` whenever a `Match` row is inserted, or changes `status` or `joinedCount`. `ping` event every 25 seconds to keep connection alive |
| `GET /api/matches/joined` | new | Role `USER` | 200 `MatchView[]`: matches where the caller has an `ACTIVE` `MatchPlayer` row, all `status`, ordered by `Booking.startAt` descending then `id` descending. Before reading, run `expire` then `finish` for the bookings of those matches, retry once on `isDeadlock`, return 409 "Yêu cầu đang được xử lý, hãy thử lại" if the retry still errors with `40P01`/`P2034`. 401, 403 |
| `GET /api/matches/:id` | new | Role `USER` | 200 `MatchDetailView`. `players` includes only `ACTIVE` rows, ordered by `joinedAt` ascending then `userId`. Before reading, run `expire` then `finish` for the match's booking, retry once on `isDeadlock`, return 409 "Yêu cầu đang được xử lý, hãy thử lại" if the retry still errors with `40P01`/`P2034`. 400 when `:id` is not a UUID. 401, 403. 404 "Không tìm thấy trận" |
| `POST /api/matches/:id/join` | new | Role `USER` | 200 `MatchDetailView`. 400, 401, 403, 404 as above. 409 in check order: `NOT_JOINABLE_MESSAGE` when match is not `OPEN`/`FULL` or `Booking.startAt` ≤ now. `ALREADY_IN_MATCH_MESSAGE` when caller is `ACTIVE`. `MATCH_FULL_MESSAGE` when `joinedCount` ≥ `capacity`. 409 "Yêu cầu đang được xử lý, hãy thử lại" on `40P01`/`P2034` |
| `POST /api/matches/:id/leave` | new | Role `USER` | 200 `MatchDetailView`. 400, 401, 403, 404 as above. 409 in check order: `HOST_CANNOT_LEAVE_MESSAGE` when caller is host. `NOT_IN_MATCH_MESSAGE` when caller is not `ACTIVE`. `NOT_LEAVABLE_MESSAGE` when match is not `OPEN`/`FULL`. `LEAVE_STARTED_MESSAGE` when `Booking.startAt` ≤ now (BR-18). 409 "Yêu cầu đang được xử lý, hãy thử lại" on `40P01`/`P2034` |

409 errors of `join` and `leave` are thrown after the transaction commits, so `EXPIRED`, `CANCELLED`, or `FINISHED` statuses written by `expire` and `finish` remain persisted (AC-5), like `MatchesService.create` and `cancel` of F-011.

Lock order:

| Route | Lock |
|---|---|
| Join match, leave match | `Venue` (`FOR SHARE`), `Court` (`FOR UPDATE`), run `expire` and `finish` for the match's booking, then `Match` (`FOR UPDATE`), then insert or update `MatchPlayer` and update `Match` |
| Routes of F-011 | Unchanged |

Join match and leave match follow the same order `Venue` → `Court` → `Booking` → `Match` as every other write route, so there is no new wait cycle. Locking `Court` serializes joins on the same court. The `CHECK` constraint `joinedCount <= capacity` from F-011 is the final guard.

Lobby events go through Postgres `LISTEN`/`NOTIFY`, so every Cloud Run instance receives the same event (ADR 0004). Notifications arrive only after the transaction commits, so clients never see rolled-back state.

## Data

| Table | Change | Migration step |
|---|---|---|
| `Match` | Function `match_notify_lobby()` calls `pg_notify('lobby', NEW."id"::text)`. Trigger `Match_notify_lobby` `AFTER INSERT OR UPDATE OF "status", "joinedCount" ON "Match" FOR EACH ROW`. No column change | expand |
| `MatchPlayer` | Unchanged. Rejoining updates the existing row by primary key (`matchId`, `userId`) | — |

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract, trigger, and ADR | `packages/shared/src/match.ts`, `packages/shared/src/match.test.ts`, `apps/api/prisma/migrations/`, `apps/api/prisma/migration.test.ts`, `docs/en/adr/2026/10/2026-10-18-0004-su-kien-phong-cho-qua-postgres-notify.md`, `PROGRESS.md`, this brief file | Zod tests for `MatchDetailView`, `MatchPlayerView`, error messages. AC-14 on real Postgres. Review with a fresh session and skill `rule-review` |
| 2 | Server: join, leave, details, joined matches, SSE stream | `apps/api/src/modules/matches/`, `PROGRESS.md` | AC-1 to AC-10 in `apps/api/src/modules/matches/join-leave.e2e.test.ts` and `apps/api/src/modules/matches/lobby-stream.e2e.test.ts`. Review with a fresh session and skill `rule-review` |
| 3 | Screen: match details, join and leave, real-time lobby, "Trận đã vào" | `apps/web/src/features/matches/`, `apps/web/src/app/App.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-11 to AC-13 in `apps/web/src/features/matches/*.test.tsx` and `App.test.tsx` |

## Edit boundaries

- May edit: the paths in the Build order table.
- Leave unchanged without approval: `AGENTS.md`, `.dependency-cruiser.cjs`, `scripts/check.mjs`, `.github/workflows/`, `apps/api/prisma/schema.prisma`, `apps/api/src/modules/auth/`, `apps/api/src/modules/admin/`, `apps/api/src/modules/venues/`, `apps/api/src/modules/database/`, `apps/api/src/modules/bookings/`, `apps/web/src/features/bookings/`, `apps/web/src/features/admin/`, `apps/web/src/features/auth/`, `apps/web/src/features/venues/`, files in `docs/en/requirements/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: multiple people joining the last slot, or joining and leaving at the same time the host cancels the match | `MatchesService.join`, `leave` | Same lock order `Venue` → `Court` → `Booking` → `Match`. `CHECK` `joinedCount <= capacity`. AC-4 and AC-10 on real Postgres. Review with a fresh session and skill `rule-review` |
| `joinedCount` out of sync with `ACTIVE` row count | `join`, `leave` | Update `MatchPlayer` and `joinedCount` in the same transaction, under `Match` lock. AC-3, AC-4, AC-10 compare `joinedCount` with `ACTIVE` row count |
| Leaking player phone numbers (BR-20) | `GET /api/matches/:id`, `GET /api/matches/joined`, SSE stream | `phone` is present only when caller is host. SSE stream sends only `id`. AC-7, AC-8, AC-9. Review with a fresh session and skill `rule-review` |
| Event not reaching another instance, or `LISTEN` connection drops | `LobbyEvents` | Postgres `NOTIFY` reaches all `LISTEN` sessions. On drop, reconnect after 1 second. Browser `EventSource` auto-reconnects. AC-9 uses two instances |
| Connection leak when client closes tab | `GET /api/matches/stream` | Cancel subscription when response closes. One `LISTEN` connection per instance, not per client |
| Leaving match right at start time (BR-18) | `leave` | Compare `Booking.startAt` ≤ now in transaction. AC-6 checks 1 ms before and at exact start time |

## Assumptions

- Only role `USER` joins, leaves, and views match details. Venue owners and admins are not match players. Unauthenticated guests still view the lobby list (F-011).
- Users can join a match on a "Pending confirmation" booking. Intake allows the lobby to show unconfirmed matches as well, with a separate label.
- Host does not leave their own match. If the host wants to stop, cancel the match (UC-9).
- `GET /api/matches/joined` includes matches where the caller is host, because the host is an `ACTIVE` person in the match (BR-14).
- Players do not see the host's phone number, because BR-20 only allows venue owners and hosts to see phone numbers. Players contact the host via another channel, or meet at the court.
- SSE events carry only `id`. Clients reload the list with their own filters, so the server does not need to know each client's filter.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Do players need to see the host's phone number? BR-20 currently does not allow it | You | none |

## Done when

- Each AC has a passing test, with the label in the test name.
- `pnpm check` passes on the final pull request.
- The reviews in "Risks and reviews" are done.
