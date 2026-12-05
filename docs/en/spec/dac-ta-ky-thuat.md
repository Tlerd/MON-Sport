# MON-Sport Technical Specification

Source: §3–§6 and §9 of the document `9. ke-hoach-web-app-dat-san-ghep-nguoi-thanh-toan.md` in the vault (version dated 12/10/2026), copied verbatim on 16/10/2026. Section numbers are kept as in the original, so `§4`, `§5`, `§6`, `§9` point to the right places.

From 16/10/2026, this file is for reference only (ADR 0002). The source of truth is `docs/en/requirements/intake-monsport-v1.md`. Do not code from this file.

## Decisions differing from the original

| Date | Decision | Replaces |
|---|---|---|
| 16/10/2026 | Split the `Booking` table right at F-001 (D2 finalized as "yes") | §2 D2 pending finalization |
| 16/10/2026 | Use Prisma 7.10.1 | Places mentioning Prisma 6 in §4.1 |
| 16/10/2026 | `Match` has no `courtId`, `startAt`, `endAt`. Court and time live only in `Booking` | Description of `Match` in document `7.` |

---

## 3. Overall Architecture

```
 [App Flutter — Android v0.3, iOS v0.4]   [Web React/Vite]
 người chơi · host                        link chia sẻ Zalo · chủ sân · đội vận hành · người dùng iPhone
     │ Authorization: Bearer + refresh          │ cookie httpOnly (app.<domain> + api.<domain> cùng site)
     └───────────────┬──────────────────────────┘
                     ▼
         NestJS API (modular monolith)  ◀── webhook SePay (HMAC) — từ v0.3
  auth · users · venues · bookings · matches · payments · reputation · notifications
  ports: AuthProvider · NotificationPort · PaymentReconciliationPort · FileStoragePort
                     │
          PostgreSQL 16 (Supabase)  ◀──  worker pg-boss (cùng image, từ v0.3)
  EXCLUDE chống trùng giờ ·            quét hạn chót mỗi phút · hết hạn trả tiền · nhắc trước giờ đá
  UPDATE có điều kiện cho suất cuối ·  outbox → FCM (app) · Web Push · ZNS (tin quan trọng)
  OutboxEvent · IdempotencyKey (v0.3)
```

**API contract for two clients:** Zod in `packages/shared` remains the single source → generate `openapi.json` → generate Dart client (`openapi-generator`, `dart-dio`). CI regenerates and **fails if different from the committed version**. Zod 4 has built-in `z.toJSONSchema()`; choose a Zod 4-compatible OpenAPI library through a quick spike.

### 3.1 Role split between web and app

| Feature | Web | Flutter App | Notes |
|---|---|---|---|
| View open matches, filter (today → nearby → matching skill level) | v0.1 | v0.3 | |
| Create match (host) | v0.1 | v0.3 | |
| Join / leave match, waitlist | v0.1 / v0.3 | v0.3 | |
| Pay via VietQR | v0.3 | v0.3 | App: **save QR image** button + **copy account number / amount / transfer note** (cannot scan QR on the same phone displaying it) |
| Host confirms "received" (batch multiple players), take attendance, confirm skill level | v0.3 | v0.3 | |
| Connect SePay for payee | v0.3 | — | OAuth screen built on web |
| Notifications | in-app + Web Push (iPhone requires "Add to Home Screen", iOS 16.4+) | **FCM push** | ZNS only for important messages |
| Public match/venue page, OG card when pasted into Zalo | v0.1 (match) · D6 (minimal venue) · v0.4 (full venue) | deep link opens app if installed | |
| Availability schedule, direct booking, recurring booking | v0.4 | v0.4 | |
| Venue owner dashboard | v0.4 | — | Venue owners do not have to install the app (4.4 §A8 #4) |
| Enter venues (operations team) | v0.1 | — | Admin page |

---

## 4. Four-Part Design

### 4.1 Court booking and time slots

**Fact to state clearly to the team:** until v0.4, venue owners have not entered schedules into the system. In v0.1–v0.3, a "court booking" on the app is **a record of a booking already finalized by phone**. `EXCLUDE` only prevents overlaps **among bookings in MONSPORT**, and cannot block walk-in customers at the venue. Therefore:
- Each `Booking` has `source` = `PHONE` (host/team calls venue owner) · `APP` (v0.4, venue owner confirms on web) · `WALK_IN` (venue owner blocks time themselves, v0.4) · `TOURNAMENT` (tournament match using the court).
- The create-match screen has a **call venue owner** button and a required checkbox "confirmed with venue owner".
- The "double booking due to system error" policy (4.2 §A2.7) only applies to overlaps **within the system** (§4.3.4).

**Overlap prevention** (hand-written migration using `prisma migrate dev --create-only`):

```sql
-- Cho phép cột thường (courtId) đi chung chỉ mục gist với khoảng thời gian
CREATE EXTENSION IF NOT EXISTS btree_gist;
-- Giờ kết thúc phải sau giờ bắt đầu, chặn dữ liệu rác từ form
ALTER TABLE "Booking" ADD CONSTRAINT "Booking_end_after_start" CHECK ("endAt" > "startAt");
-- Hai booking còn sống trên cùng sân con không được chồng giờ; '[)' cho phép liền kề 19–20h rồi 20–21h
ALTER TABLE "Booking" ADD CONSTRAINT "Booking_no_overlap"
  EXCLUDE USING gist ("courtId" WITH =, tstzrange("startAt","endAt",'[)') WITH &&)
  WHERE ("status" IN ('HOLD','CONFIRMED'));
```

| Rule | Implementation |
|---|---|
| Overlap error | `HttpExceptionFilter` catches code `23P01` → **409** "Khung giờ này vừa có người đặt" (Vietnamese, not 500). How Prisma 6 reports this code has not been verified — write a test for it first |
| Expired HOLD | Only appears from v0.3 (M2 only has `CONFIRMED`). Constraints cannot read `now()`, so before inserting, in the same transaction, change expired `HOLD`s **of that exact court** to `EXPIRED`; the per-minute scan job handles the rest and writes to the outbox so the related match is updated + the host is notified |
| Time grid | DB allows odd minutes; UI selects in 30-minute steps |
| Timezone | Store `Timestamptz(3)`; display `Asia/Ho_Chi_Minh` (`date-fns-tz` — not yet installed in repo) |
| Multi-sport court | `Court.sports Sport[]` replaces `sport` (P2 of `7.` §10) — do this in M2 as well since the table is already being modified |
| Combined court (1 11-a-side pitch = 2 7-a-side pitches) | **Not implemented in Phase 1.** Each `Court` is an independent booking unit |
| Tournament match | Proposal for v0.2: when scheduling a `Fixture` onto a court, create a `Booking` with `source = TOURNAMENT`, otherwise regular matches could overlap with active tournament hours (~3h) |
| Supabase | Verify `btree_gist` can be enabled on the real project right when created; with Prisma 6, `directUrl` is needed for migrations (the app goes through the pooler) |

**Availability schedule (v0.4):** `OpeningRule` (court, day of week, open time, close time) + `PriceRule` (court, day of week, time slot, price/hour). Availability schedule = grid generated from opening hours **minus** active bookings. CDN cache 30–60s for public pages; **never** cache the "available to book" decision.

**Weekly recurring booking (v0.4):** `BookingSeries` pre-generates 8 weeks as real `Booking`s; a nightly job generates more; any session hitting `EXCLUDE` notifies the venue owner and host (`7.` §5.1). Cancelling the whole series = cancel future sessions, keep history.

### 4.2 Matchmaking

#### Two status axes of a match — do not mix

| Axis | Where stored | Values |
|---|---|---|
| **Full or not** | `Match.status` (existing enum) | `OPEN` (slots available) ↔ `FULL` (no slots left) · `CANCELLED` · `FINISHED` |
| **Court finalized or not** | `Match.confirmedAt` (new column v0.3) | Mode A: equal to match creation time. Mode B: null until enough players have paid |

`FULL` only means no slots left: if someone leaves, it returns to `OPEN`, and `confirmedAt` does not change. Thanks to this, a finalized Mode B match with open slots can still accept more players, and a match with `quorumMin = capacity` does not skip the finalization step.

#### Participants — one source of truth for seats, one for money

| `MatchEntry.status` | Holds slot? | Meaning |
|---|---|---|
| `REQUESTED` | no | Stranger requesting to join a match that requires approval (versus sports, 4.2 §A2.2 L2) |
| `ACTIVE` | **yes** | Currently holding a slot. Mode B before the payment window opens = "holding a slot" |
| `LEFT` · `EXPIRED` · `REJECTED` | no | Left match · payment expired · rejected |

**Invariant:** `Match.joinedCount` = number of `ACTIVE` rows. Only two places may change this number: transitioning **into** `ACTIVE` (run the conditional UPDATE below) and transitioning **out** of `ACTIVE` (`joinedCount - 1`, `FULL → OPEN`, promote the first waitlisted player in the **same transaction**). `REQUESTED → REJECTED` does not touch `joinedCount`. Write a test comparing `joinedCount` against `COUNT(*)` after every scenario.

Payment status lives **only** in `PaymentRequest` (§4.3), never duplicated in `MatchEntry`. Post-match attendance is stored in a separate column `attendance` = `ATTENDED` / `NO_SHOW`.

`UNIQUE(matchId, userId)` remains unchanged, so a player who left and rejoins **updates the existing row back to `ACTIVE`**, instead of inserting a new row (inserting would break the waitlist promotion transaction).

**Last-slot race (implemented in M3):**

```sql
-- Tăng chỗ chỉ khi còn chỗ: điều kiện và phép tăng nằm trong một câu nên hai người không cùng lấy được suất cuối
UPDATE "Match" SET "joinedCount" = "joinedCount" + 1,
  -- Lấy đúng suất cuối thì chuyển FULL ngay trong cùng câu, không cần câu thứ hai
  "status" = CASE WHEN "joinedCount" + 1 = "capacity" THEN 'FULL' ELSE "status" END
-- Chỉ trận còn suất mới bị đổi; 0 dòng → 409 "Trận đã đủ người"
WHERE "id" = $1 AND "status" = 'OPEN' AND "joinedCount" < "capacity";
```

Then write `MatchEntry` (`ACTIVE`) in the same transaction. Anti-pattern to avoid: counting first and then inserting.

#### Match state transition table

| When | Event | Result | Mode |
|---|---|---|---|
| Create | Host creates match, court already finalized by phone | `OPEN`, `confirmedAt = now`, `Booking CONFIRMED` | A |
| Create | Host opens quorum match | `OPEN`, no booking yet. App shows "court not held yet — court may be booked by someone else" | B |
| Before deadline | Host/team calls venue owner, venue owner agrees to soft hold | `Booking HOLD`, `expiresAt` = deadline, held **up to 4h** (4.2 §A2.4 option 1). App shows "court held until 17:00" | B |
| Before deadline | `ACTIVE` count reaches `quorumMin` | **Open payment window:** every `ACTIVE` player without a payment request receives one; window closes at deadline, minimum 30 minutes from opening | B |
| Before deadline | `CLAIMED`/`CONFIRMED` payment requests reach `quorumMin` | **Finalize:** `confirmedAt = now`. If soft hold exists → `HOLD → CONFIRMED` (query below). If no soft hold or soft hold expired → insert `Booking CONFIRMED`; if `23P01` occurs → **"enough players, lost court"** branch: notify host to find another court/time, players leaving are not penalized, if unresolved past `startAt − 60'` then cancel | B |
| Deadline | Not enough players have paid | `CANCELLED` (`QUORUM_FAILED`), `Booking HOLD → EXPIRED`. Anyone who **already** paid → host has a 100% refund obligation. Anyone who held a slot without paying → −5 points. Everyone else has no deduction | B |
| Any time | `joinedCount` reaches `capacity` / someone leaves | `FULL` / back to `OPEN` | A, B |
| Any time | Host cancels | `CANCELLED`, 100% refund obligation for everyone who paid; host cancelling under 6h → −5 same as players | A, B |
| After match time | Host takes attendance | `FINISHED` (from `OPEN` or `FULL`), generates reputation events | A, B |
| `endAt` + 12h | Host does not take attendance | Job auto-marks `FINISHED`, does **not** generate reputation events | A, B |

```sql
-- Chỉ chốt khi giữ mềm còn hạn; 0 dòng nghĩa là giữ mềm đã hết hoặc đã bị dọn → đi nhánh chèn booking mới
UPDATE "Booking" SET "status" = 'CONFIRMED', "expiresAt" = NULL
WHERE "id" = $1 AND "status" = 'HOLD' AND "expiresAt" > now();
```

**Mode B display text (replaces text in 4.2 §A2.4):**
- `Cần 8 người trả tiền trước 17:00 hôm nay. Hiện 5 người giữ suất.`
- `Giữ suất miễn phí. Đủ 8 người giữ suất thì bạn mới phải trả. Không đủ người trả thì kèo tự hủy và host chuyển lại 100%.`

Players **below 60 reputation points**: holding a slot requires immediate payment (10-minute payment request deadline), following the rule "below 60 pts must prepay 100%" (4.2 §A2.5).

**App auto-selects mode (4.2 §A2.4 "don't force users to choose"):** first version uses a hard rule, changeable by host — 7-a-side football, volleyball, or time before 17h → B; everything else → A. Measure % of matches reaching quorum (target > 65%, 4.4 §A7.2) to tune the rule.

**Last-minute discount (4.2 §A2.4):** interpret "60 minutes left" as **60 minutes before the deadline**. Who absorbs the discount is not in the docs → proposal: host toggles on/off, discount is deducted from the host's share.

**Background jobs:** `pg-boss` does not share transactions with Prisma, so besides scheduled jobs (`startAfter`), there must be a **per-minute scan job** looking for passed deadlines. Every job re-reads state before acting, because a job can run late or twice.

**Reputation (4.2 §A2.5):** `ReputationEvent` table + cached score on `User` (starts at 100). No-show −20 · cancel under 6h −5 · complete match +2 · good host rating +3. Below 60: must prepay 100%. Below 40: 30-day lock — check lock **in DB** on every write operation, because 7-day web JWTs cannot be revoked. Add missing doc rule (proposal): after lock expires, reset to 60; **a host with an unfulfilled refund obligation overdue by 7 days cannot create paid matches**.

**Skill level (4.2 §A2.3):** v0.1 self-declared 4 levels (`PlayerSkill` already exists). v0.3 adds 1-tap host confirmation after the match. Import skill levels from tournament results and OpenSkill/Elo in **v1.0** (4.2 §A3; `7.` §5.3).

**Four flows:** v0.3 implements L1 (join an existing match) + L2 (team short on players: suggest by sport, skill level, past play at that venue, reputation; batch invite; notification with "Join" button). L3, L4 belong to v0.5 — the schema only needs not to block them (matches can attach `teamId` later).

### 4.3 Payments

#### 4.3.1 Principles (4.2 §A2.6 + legal lookup)

- Money **never** passes through MONSPORT's account. No wallet, no balance, no deposit holding.
- Decree 52/2024/NĐ-CP classifies **collection and disbursement support** and **electronic payment gateways** as intermediary payment services requiring an SBV license (Article 22 Clause 1 — per summary, full text not yet read); Article 8 Clause 7 prohibits providing them without a license. The model "only display payee's QR + read balance changes for reconciliation" **appears** to fall outside, but **there is no written confirmation yet** → consult a lawyer before 09/2027.
- Three additional points for the lawyer: (1) first 3 months the team hosts 100% of matches themselves (4.4 §A8 #2), meaning strangers' money enters members' personal accounts; (2) E-commerce Law + Decree 248/2026 (effective 01/07/2026): does an app letting hosts sell slots to strangers need to register as an e-commerce platform (requires a legal entity); (3) storing hosts' bank transaction data under Law 91/2025 (§4.3.5).
- Competitor Datsan247 accepts transfers into their company account (i.e., holding money) — **do not copy**.

#### 4.3.2 Money flow by mode

| | Mode A (book court first) | Mode B (book only when quorum met) |
|---|---|---|
| When to pay | Immediately upon joining match (10-minute deadline, like the 10-minute hold in 4.2 §A2.1) | When payment window opens (D3); players < 60 pts pay immediately when holding a slot |
| Pay to whom | Host | Host (D4) |
| Failed to pay in time | Request `EXPIRED`, player `EXPIRED`, release slot to waitlist | Same as left, plus −5 points |
| Host allows "pay at venue" | Allowed, for players ≥ 60 points (no payment request created) | No |
| Not enough players | Host bears the cost (4.2 §A2.4) | Cancel; only those who already paid need a refund |

#### 4.3.3 VietQR

- **Self-generate payload** per EMVCo/NAPAS standard on the server (pure function in `packages/shared`, with CRC16 tests against sample vectors): field 38 (bank BIN + account number, service `QRIBFTTA`), 53 = `704`, 54 = amount (integer VND), 62.08 = transfer note, 63 = CRC16/CCITT-FALSE. API returns `qrPayload` string + individual fields; web renders with `qrcode` library, Flutter with `qr_flutter`. `img.vietqr.io` is fallback only (transfer note max 50 chars, no special characters).
- **Payment code** in transfer note: `MS` + 6 base32 chars excluding ambiguous characters (0/O, 1/I), `UNIQUE`. Keep the note short because each bank truncates differently.
- Note from SePay: VietinBank personal/household business accounts must include the string `SEVQR` in the transfer note; BIDV (personal/household business), OCB, MSB require virtual accounts — check the payee's bank when they connect.
- **Acceptance:** successfully scanned by at least 5 popular banking apps in the area (selected based on December interviews).

#### 4.3.4 Payment confirmation and refund obligations

**`PaymentRequest.status`** — single source of truth for money: `PENDING` (awaiting payment) → `CLAIMED` (player taps "I have transferred" — **holds slot even before host confirms**) → `CONFIRMED` (host confirms or webhook matches) · `DISPUTED` · `EXPIRED` (timed out while `PENDING`) · `CANCELLED`.

| Tier | Method | When |
|---|---|---|
| 0 — manual (default) | Host sees `CLAIMED` list, checks multiple players, and taps "received" once | v0.3, all payees |
| 1 — SePay OAuth2 | Payee consents on SePay screen (scopes `bank-account:read`, `transaction:read`, `webhook:write`), app auto-creates webhook on their account; each person uses their own Free plan | v0.3 S5, optional |
| 2 — Bank Hub (SePay) | Embed bank-linking screen in app | Only when SePay quotes pricing/partner terms; not yet planned |

**SePay Webhook** (`POST /api/webhooks/sepay/:connectionId`):
1. Enable `rawBody: true` when creating the NestJS app — signature verification needs the raw body, whereas currently the body is already parsed.
2. Verify HMAC-SHA256: `X-SePay-Signature` header (`sha256=…`) + `X-SePay-Timestamp`, signing string `{timestamp}.{raw_body}`. SePay's sample rejects skew over 300 seconds — check whether retries re-sign the timestamp before setting the threshold.
3. Save `BankTransaction` with `UNIQUE(provider, providerTxnId)` — this is webhook deduplication (SePay does not send `Idempotency-Key`), then return `{"success": true}` immediately; process further via outbox.
4. Match **code first, amount second**; missing/excess/wrong code → goes to payee's "pending manual confirmation" queue. SePay retries up to 7 times, so processing twice must produce the same result.

**Cancellation/refund (4.2 §A2.7) in the non-custodial model:**

| Situation | Original policy | Who bears it (original) | What the app does |
|---|---|---|---|
| Cancel > 24h before | 100% refund | — | `RefundObligation` 100% host → player; remind host until player taps "received refund" |
| Cancel 6–24h before | 50% refund or reschedule | Split 50/50 with venue | 50% obligation host → player, or transfer slot to another match with the same host. The "split with venue" part is between host ↔ venue owner: from v0.4 record venue → host obligation if venue is in the system |
| Cancel < 6h before | No refund, transferable | Booking player | Leave match; if waitlist fills the slot → 100% refund obligation from host (D7); −5 points |
| Quorum not met | 100% refund, no point deduction | — | Only those who **already** paid get a refund obligation (D3); no point deduction for players who paid |
| No-show | Forfeit payment, −20 | Booking player | Record `ReputationEvent`, no refund |
| Venue cancels (rain, incident) | 100% refund + voucher | Venue | Refund chain: venue → host (record obligation from v0.4; before that, host handles it) → player (100% obligation). **No vouchers** (stored value, close to a balance) → replace with waitlist priority on the next match — needs team agreement |
| Double booking due to system error | 100% refund + find replacement venue within 3km in 5 minutes | **MONSPORT** | `EXCLUDE` prevents overlaps in the system; if it still happens (code bug), the team compensates from the shared fund. "Find replacement venue in 5 minutes" is not possible without availability schedules (v0.4) → before v0.4 only promise "immediate notice + suggest other venues in the list" |
| Host cancels | (not in docs) | Host | 100% obligation for everyone who paid; host cancelling under 6h → −5 |

Dispute ("I have transferred" while host says not received): `DISPUTED`, player uploads receipt image, operations team reviews. No money is held by MONSPORT, so the app only arbitrates via reputation.

#### 4.3.5 Why auto-reconciliation is not enabled for everyone

- Lookup on 12/10/2026: one SePay account **cannot** monitor another person's bank account unless the account owner authenticates themselves (e.g., VPBank requires OTP in the banking app, name + national ID must match).
- The Free plan of 50 transactions/month counts **all** transactions on that account, not just match fees; exceeding the quota keeps running and bills later. A host with 3 matches/week × 10 players ≈ 120 transactions/month (estimated) will exceed it → advise hosts to use **a dedicated bank account for collecting match fees**, and warn about fees upfront.
- **Personal data:** the webhook pushes every transaction on the host's account (sender name, transfer note). Only store full details for **code-matched** transactions; unmatched transactions keep `providerTxnId` + amount for deduplication, delete transfer note after 30 days; obtain explicit consent when connecting.
- Casso charges annually and has an RPA connection mode (logging into the bank on behalf of the account owner) — avoid.

#### 4.3.6 Distribution channels and payments

| Channel | Rule | Consequence |
|---|---|---|
| App Store | Guideline 3.1.3(e): physical goods/services consumed outside the app **must use a payment method other than IAP** | VietQR is valid; state in review notes that QR is only for paying court fees (3.1.1 notes banning QR to unlock digital content). Also: 4.8 (third-party login) and 5.1.1(v) (account deletion) — D10 |
| Google Play | Play Billing exception includes "physical services"; personal accounts require closed testing 12 testers × 14 days; must have account deletion | VietQR is valid |
| Zalo Mini App | "Mini Apps with payment features must integrate Checkout SDK"; unclear whether showing VietQR directly is allowed | Second reason to shelve Mini App; if revisited, email `hotrodoitac@zaloplatforms.com` first |

### 4.4 Login and notifications

| | Web | Flutter App |
|---|---|---|
| Session | Existing httpOnly cookie | `POST /auth/login` returns `accessToken` (15 minutes) + `refreshToken` (30 days, rotating, stored in `DeviceSession`); stored using `flutter_secure_storage` |
| Guard | `JwtAuthGuard` accepts both: **if `Authorization: Bearer` header is present, use header only**, otherwise read cookie | |
| Provider | Mock `AuthProvider` until v0.3; then Zalo OAuth v4 | Same as web, via system browser + PKCE (D10, unverified) |
| Account merging | Phone number is the merge key (`7.` §6) | Same as web |
| Force update | — | API returns `minSupportedVersion`; older apps are blocked and open the store page (`8.` §7.3) |
| Notifications | `Notification` table + Web Push | **FCM** (Android v0.3; iOS via APNs in v0.4), 0 VND |
| Important messages | ZNS 200–300 VND/msg (transfer request/OTP template: 300 VND), requires OA + funded ZBS account | Same as web |
| Deduplicate on weak network | `Idempotency-Key` header required for: join match, hold slot, book court, "I have transferred", "received". **Webhook does not use this header** (§4.3.4) | Same as web; app has **no** offline queue for booking/paying (must be online) |

---

## 5. Data Model

| Table | Add/Change | Version |
|---|---|---|
| (all `DateTime`) | → `@db.Timestamptz(3)` | **M2 (now)** |
| `Court` | `sport` → `sports Sport[]` | M2 |
| `Booking` *(new)* | courtId, startAt, endAt, status `HOLD/CONFIRMED/CANCELLED/EXPIRED`, expiresAt?, source `PHONE/APP/WALK_IN/TOURNAMENT`, createdById, priceTotal Int?; `CHECK` + `EXCLUDE` | M2 |
| `Match` | + bookingId? (unique), + joinedCount (0) | M2–M3 |
| `Match` | + mode `HOST_FIRST/QUORUM`, quorumMin?, quorumDeadline?, confirmedAt?, paymentWindowEndsAt?, cancelReason?, requireApproval, payeeAccountId?, allowPayAtVenue | v0.3 |
| `MatchEntry` | + status (`ACTIVE`, `LEFT` in M3; add `REQUESTED`, `EXPIRED`, `REJECTED` in v0.3), attendance?, leftAt? | M3 · v0.3 |
| `WaitlistEntry` *(new)* | matchId, userId, createdAt; `UNIQUE(matchId,userId)` | v0.3 |
| `ReputationEvent` *(new)* + `User.reputation`, `User.lockedUntil` | userId, type, delta, matchId? | v0.3 |
| `SkillConfirmation` *(new)* | matchId, raterId, userId, sport, verdict | v0.3 |
| `PayoutAccount` *(new)* | ownerType `USER/VENUE`, ownerId, bankBin, accountNumber, accountName, reconcileMode `MANUAL/SEPAY`, sepayConnectionId? | v0.3 |
| `PaymentRequest` *(new)* | code `UNIQUE`, matchEntryId?/bookingId?, payeeAccountId, payerId, amount Int, status (§4.3.4), expiresAt, claimedAt?, confirmedAt?, confirmedBy `HOST/WEBHOOK`, receiptUrl? | v0.3 |
| `BankTransaction` *(new)* | provider, providerTxnId, payeeAccountId, amount, content? (deleted after 30 days if unmatched), occurredAt, matchedRequestId?; `UNIQUE(provider, providerTxnId)` | v0.3 |
| `RefundObligation` *(new)* | paymentRequestId, fromAccountId, toUserId, amount, reason, status `OPEN/DONE/DISPUTED`, dueAt | v0.3 |
| `IdempotencyKey` *(new)* | userId, endpoint, key, requestHash, responseJson, expiresAt; `UNIQUE(userId, endpoint, key)` | v0.3 |
| `OutboxEvent` *(new)* | type, payload Json, nextAttemptAt, attempts, sentAt? (worker fetches 50 rows `FOR UPDATE SKIP LOCKED`) | v0.3 — M3 still writes `Notification` in the same transaction as prompt 5 |
| `DeviceSession` *(new)* | userId, refreshTokenHash, deviceName, pushToken?, appVersion, expiresAt, revokedAt? | v0.3 |
| `AuditLog` *(new)* | actorId, action, entity, entityId, before/after Json | v0.3 (all money operations) |
| `OpeningRule`, `PriceRule`, `BookingSeries` *(new)* | §4.1 | v0.4 |

Money: integer VND in every table. `Match.pricePerSlot` becomes "display only" from v0.3 — the actual amount lives in `PaymentRequest.amount`.

**Migration note:** adding an enum value (`ALTER TYPE … ADD VALUE`) and using it immediately in the same migration throws "unsafe use of new value" — split into two migrations.

---

## 6. API (REST, `/api` prefix)

| Version | Main endpoints |
|---|---|
| M2 | `GET/POST /venues`, `POST /venues/:id/courts` (admin) · `POST /matches` (create `Booking` + `Match` in 1 transaction) · `GET /matches?sport&date&near&level` · `GET /matches/:id` |
| M3 | `POST /matches/:id/join` · `POST /matches/:id/leave` · `POST /matches/:id/cancel` · `GET /notifications`, `POST /notifications/:id/read` |
| v0.3 — match | `POST /matches/:id/soft-hold` (record soft hold) · `POST /matches/:id/requests/:entryId/approve` · `…/reject` · `POST /matches/:id/waitlist` · `POST /matches/:id/attendance` · `POST /matches/:id/skill-confirmations` · `POST /matches/:id/invites` (batch invite) |
| v0.3 — money | `GET/POST /payout-accounts` · `GET /payment-requests/:id` (returns `qrPayload`) · `POST /payment-requests/:id/claim` · `…/dispute` · `GET /payee/pending` (pending confirmation list) · `POST /payment-requests/confirm-batch` · `GET /refund-obligations` · `POST /refund-obligations/:id/done` · `POST /webhooks/sepay/:connectionId` · `GET /oauth/sepay/callback` |
| v0.3 — account | `POST /auth/refresh` · `POST /devices` (push token) · `DELETE /users/me` (delete account) · `GET /app-config` (`minSupportedVersion`) |
| v0.4 | `GET /courts/:id/availability?date` · `POST /bookings` (direct booking) · `POST /bookings/:id/confirm` · `…/cancel` (venue owner) · `POST /booking-series` · `GET /venues/:slug` (public) · `GET /owner/reports/daily` |


---

## 9. Testing and Acceptance

| # | Criterion | Version |
|---|---|---|
| 1 | 50 concurrent requests booking the same court, same time → exactly 1 succeeds, 49 receive 409 in Vietnamese (CI, real Postgres) | M2 |
| 2 | Adjacent 19–20h and 20–21h can be booked; different courts can be booked; cancel then rebook works | M2 |
| 3 | Two players race for the last slot → 1 joins, 1 receives "Trận đã đủ người"; match auto-sets `FULL`; leaving returns to `OPEN` | M3 |
| 4 | After every join/leave/approve/reject/expire scenario: `joinedCount` = number of `ACTIVE` rows | M3 · v0.3 |
| 5 | A player who left can rejoin (updates existing row, no UNIQUE error) | M3 |
| 6 | Times display correctly in `Asia/Ho_Chi_Minh` on web and app | M2 |
| 7 | Web is usable on a 390px screen | M3 |
| 8 | Mode B, `quorumMin = capacity`: still goes through the payment window and finalizes properly; finalized match with open slots still accepts players | v0.3 |
| 9 | Deadline job runs twice, or runs concurrently with the finalize query → same result | v0.3 |
| 10 | Player leaves match → first waitlisted player is promoted in the same transaction and receives a notification | v0.3 |
| 11 | Player who tapped "I have transferred" does not lose their slot even if host has not confirmed | v0.3 |
| 12 | Webhook sent 7 times → 1 `BankTransaction`; invalid signature → 401; wrong code → goes to manual confirmation queue | v0.3 |
| 13 | Resending same `Idempotency-Key` → same response, does not create a second record | v0.3 |
| 14 | VietQR can be scanned by ≥ 5 banking apps; CRC matches sample vectors | v0.3 |
| 15 | Android app runs on a low-end device, simulated 3G network; push arrives within 30 seconds | v0.3 |
| 16 | Availability schedule = opening hours minus active bookings, accurate even across midnight | v0.4 |
| 17 | Recurring booking series hits an overlap → notifies venue owner + host, does not break the entire series | v0.4 |
