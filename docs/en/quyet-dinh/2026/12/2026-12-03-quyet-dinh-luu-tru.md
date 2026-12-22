# Decision Archive

This file keeps the verbatim rows of `HUMAN_DECISIONS.md`, along with the user's words. Briefs, ADRs, and rules refer to a decision by number. Look up that number here when `HUMAN_DECISIONS.md` no longer has that row, or when you need the original wording.

- `HUMAN_DECISIONS.md` only keeps items still waiting on the user and rules currently in effect, written briefly.
- When a row is replaced by a new row, or its default has been completed and is no longer waiting on anyone, move that row here in the same PR. Keep the number. Do not delete it.

## Full Snapshot as of 03/12/2026

This is the full content before trimming. Rows 67 and 68 were replaced by row 81. Row 50 only replaces the "agent does not merge" part of row 49; the part deferring release, pre-release, and staging remains in effect. Row 53 was completed with brief F-035. The Argon part of rows 73, 75, and 80 was replaced by row 81.
### Open

The "Blocks" column lists work stopped by the question. "No" means work continues using the default.

| # | Question | Current Default | Blocks | Source |
|---|---|---|---|---|
| 1 | Number of courts per venue, football pitch sizes, and cities | Demo data | Real pilot | intake |
| 2 | Pilot date | Not set | Real pilot | intake |
| 3 | Daily bookings after 6 months | Not set | Infrastructure sizing | intake |
| 4 | Does Law 91/2025 require more than the consent checkbox and notice of F-003? And the final text of the notice (`PRIVACY_NOTICE` in `packages/shared/src/account.ts`). Needs legal counsel | Existing consent checkbox and notice | Real pilot | F-003 |
| 5 | Will the Google Cloud trial become the production environment (ADR 0003, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`)? Should `--no-cpu-throttling` be kept for Web Push at higher cost (ADR 0005)? | Keep this flag | No | F-014 |
| 6 | Does venue owner data require separate consent, or is the contract with the venue sufficient? Until account deletion exists, admin deletes manually on request | Admin deletes manually | No | F-003 |
| 8 | Is the BR-30 limit suitable for venues where players share one Wi-Fi? Check after the first pilot week | Existing limit | No | F-006 |
| 9 | (a) Do search results pre-select the court when only one court matches? (b) Does cancellation notify the other party (UC-14 has no cancel event yet)? Can a venue owner cancel after start time? (c) Do other players need the host's phone number? | (a) no (b) no notification, cannot cancel after start time (c) no | No | F-009, F-010, F-012 |
| 10 | Does the expiration rate include bookings cancelled after confirmation? | Not included | No | F-016 |
| 11 | Choose an SMS provider and register the brandname. Complete the Google console steps in brief F-004, then send the client ID | Not set | F-004 step 4 (live), then F-018 (Zalo, OTP via ZNS) | F-004 |
| 12 | A player (not the host) taps the "Match Cancelled" card: which screen should the app open? "My Schedule" currently does not show cancelled matches | Open "My Schedule" (QA F-023 D-1, medium severity) | No | QA F-023 question 2 |
| 13 | Does tapping a notification open the specific booking or match screen (`/lich-cua-toi/:id`, `/chu-san/yeu-cau/:id`), or only the list screen? | List screen. Switching to detail screens needs a venue owner screen brief | No | QA F-023 question 1 |
| 14 | Should notification cards in the app display the received time (`createdAt`) like on web? | Not displayed | No | QA F-023 question 3 |
| 15 | Should Web Push run on the `/app/` app? Registration is currently tied to the web `sw.js` at scope `/` | No | No | brief F-023 |
| 16 | Is a "Show more" button needed when `unreadCount` exceeds the 50 items returned by the API? | No | No | brief F-023 |
| 17 | Items 4 to 6 of QA F-020 (read `docs/en/qa/2026/10/2026-10-30-F-020-qa.md`) | Defaults in the QA file | No | QA F-020 |
| 18 | Do users who have not joined a match need to see "Full" matches in the Lobby? | No. Full matches disappear from the feed | No | QA F-022 question 1 |
| 19 | When a "Confirmed" booking is less than 6 hours before start time, can the host cancel the match? | No. The app hides "Cancel Match" and points to "My Schedule". Server returns 409 (BR-11) | No | QA F-022 question 2 |
| 20 | May the `mobile-lobby` flow create a real booking request on the test venue after each deploy? | Yes, on `VERIFY_VENUE` | No | QA F-022 question 3 |
| 21 | May match cards be longer than 3 lines? | Yes, 4 lines | No | QA F-022 question 4 |
| 22 | Does a venue owner have a Lobby tab in the app? | No tab. Venue owners enter via URL and view-only | No | QA F-022 question 5 |
| 23 | Does a host see their own match in the Lobby feed? | Yes | No | brief F-022 |
| 24 | Default price per slot when creating a match: 0, or court price split evenly across slots? | 0 | No | brief F-022 |
| 25 | Should push notifications be sent when someone joins or leaves a match? | No | No | brief F-022 |
| 27 | Do venue owners and admins have MCP tools (confirm booking, close court)? | No. Initial version only has user tools | No | `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md` |
| 28 | When a booking has a match, should the venue owner's reject sheet in the app warn "The match with N players will be cancelled"? Requires API change | No warning | No | QA F-024 question 1 |
| 29 | Does a venue owner with multiple venues need venue filter chips on the Requests tab in the app? | No. One combined list, each card shows the venue name | No | QA F-024 question 2 |
| 30 | Is the Requests tab sorted by confirmation deadline (most urgent first) or by play time? | By play time (`startAt` ascending) | No | QA F-024 question 3 |
| 31 | May request cards in the app be 7 lines long (`DESIGN.md` allows at most 3)? | Yes, 7 lines per brief F-024 | No | QA F-024 question 4 |
| 32 | When a request card shows "Expired", should the two buttons be disabled? | No. Server returns 409 and the app removes the card | No | QA F-024 question 5 |
| 33 | Does a venue owner need to enter a reason when rejecting? Requires schema and notification changes | No | No | brief F-024 |
| 34 | Does the "Today's Bookings" section of Court Schedule in the app need an API filtered by date and venue? Currently the app fetches all venue owner bookings and filters locally | No. App filters. Revisit once daily booking volume is known (item 3) | No | QA F-025 question 1 |
| 35 | Does the Court Schedule grid in the app need to separate booked slots (with guest name), past slots, and free slots shorter than 1 hour? Requires changing `SlotRow` | Not separated. Details are in "Today's Bookings" | No | QA F-025 question 2, brief F-025 |
| 36 | Is `VERIFY_VENUE` on live a dedicated test venue? The `verify-flow` flow leaves `CANCELLED` bookings, and the cancellation rate counts them | Yes, a dedicated test venue | No | QA F-025 question 3 |
| 37 | Do the Court Schedule date chips in the app need "Yesterday" and a date picker beyond 7 days? | No. 7 days from today | No | QA F-025 question 4 |
| 38 | Does Court Schedule in the app need to auto-refresh every 15 seconds? | No | No | QA F-025 question 5 |
| 39 | Does the Revenue tab in the app need booked hours and occupancy rate per court? Requires changing API, `packages/shared`, web, and app | No. Venue total only | No | QA F-026 question 1 |
| 40 | Does a venue owner with 2 or more venues need an "All Venues" option with total revenue? Requires a new API | No. View per venue | No | QA F-026 question 2 |
| 41 | Should live screenshots from `verify-flow` mask revenue figures and charts? The flow opens the first venue, which may be a real venue | Mask `[data-testid="metric-grid"]` and charts on live | No | QA F-026 question 3 |
| 42 | Does the app need a "Peak / Off-peak Hours" card like web? | No | No | QA F-026 question 4 |
| 43 | Should percentages be rounded to integers, or one decimal place like web? | Integer, and "<1%" when greater than 0 and less than 0.5% | No | QA F-026 question 5 |
| 44 | Should prices in "Unpaid" be formatted as "120.000đ" or "120k"? | "120.000đ" | No | QA F-026 question 6 |
| 45 | Does registration with phone number and password require OTP verification? Requires changing API, web, app, and incurs SMS cost | No OTP required | No | QA F-027 question 1 |
| 46 | Does logout need to revoke the session on the server? Copied cookies stay valid for 30 days. Requires storing sessions or setting `sessionsValidFrom`, logging out all devices | Delete cookie only | No | QA F-027 question 2 |
| 47 | Does a locked account message need a next-step instruction? | Change message to "Account has been locked. Contact MONSPORT admin" | No | QA F-027 question 3 |
| 48 | Does an admin logged in on the app need a "Log Out" button? | Add a "Log Out" button below the link. Done in PR "fix: QA defects of F-027" | No | QA F-027 question 4 |
| 51 | Can the host change the join mode ("Instant Join" or "Host Approval") after creating a match? | No (BR-49) | No | F-028 |
| 52 | Does a "Host Approval" match auto-approve players who have played with the host before? | No | No | F-028 |
| 53 | Should the app Lobby hide "Host Approval" matches until the app brief is ready? Currently tapping "Join Match" on the app sends a request, but the app does not show "Pending Approval" yet | Do not hide | No | F-028 |
| 54 | Approve V2 intake (`proposed`) and the order W1 to W7 in `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. W6 (payments) and W7 (MCP) are not built until you approve | Agent builds W1 (F-028) first, per the "start working" instruction on 10/11/2026 | No | V2 |
| 55 | Names of the three skill levels (F-029) | Beginner, Intermediate, Advanced | No | F-029 |
| 56 | Does the Google flow require choosing a skill level during registration? | No | No | F-029 |
| 57 | Recurring booking: skip and report conflicting sessions, or cancel the whole series? (F-030) | Skip and report | No | F-030 |
| 58 | Maximum weeks for recurring booking (F-030) | 12 | No | F-030 |
| 59 | Can staff cancel bookings and mark them as paid? (F-031) | No | No | F-031 |
| 60 | Rules for reputation score and no-shows (F-032) | 1 to 5 stars, or No-show with no stars. Score is average stars and no-show count | No | F-032 |
| 61 | Who sees the reputation score? (F-032) | Host only, in the approval queue | No | F-032 |
| 69 | Personal access tokens for MCP: maximum count and expiry? (F-037) | 5 active tokens, 30 or 90 day expiry | No | F-037 |
| 70 | Is a stdio command (local bridge) needed as in MCP plan step 3? Claude Code connects directly to `/api/mcp` over HTTP with an `Authorization` header | Do not build stdio command | No | F-037 |
| 71 | OAuth connections for MCP: maximum connections and token lifetimes? (F-038) | 10 active connections. Access token 1 hour. Refresh token rotates, expires after 30 days unused. A connection lives at most 90 days | No | F-038 |
| 72 | Which hosts does the authorization server accept `client_id` (CIMD) from? (F-038) | Only `claude.ai`. Add hosts via `OAUTH_CIMD_HOSTS`. Dynamic client registration (DCR) is disabled | No | F-038 |
| 76 | Should `ANTHROPIC_API_KEY` be added to GitHub to run the Maintain loop on GitHub's `schedule` workflow? | Run on the dev machine via Task Scheduler | No | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 77 | Besides GitHub email when a new `maintain` issue is opened, should notifications be sent via Telegram? | GitHub email only | No | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 78 | When to switch `.github/approval-policy.json` from `observe` to `enforce`? In `enforce`, PRs changing the harness (all paths in the `harness` rule of the policy file: `.github/`, `.githooks/`, `.claude/`, `.agents/`, `.gemini/`, `scripts/`, `harness/`, `AGENTS.md`, `REVIEW.md`, `package.json`, `vitest.config` files, gitleaks, OSV, and ZAP configs) only merge when the repo owner runs `node scripts/merge.mjs <n> --human`. PRs changing schema, booking, match, finance, login, admin, MCP, or personal data need a clean `rule-review` marker | `observe`: `merge.mjs` only prints `POLICY (observe)`, agents still auto-merge | No | issue #323 |

### User-Only Tasks

| Task | Why an agent cannot do it |
|---|---|
| Run `verify-flow` on live and send the result | Needs the user's machine and account. Agents do not log in to live with a password on their own. Account is in `D:/runenv/verify.env` (PR #246). Command: `node .agents/skills/verify-flow/scripts/run.mjs --target live` |
| Set `VERIFY_PLAYER2_PHONE` and `VERIFY_PLAYER2_PASSWORD` (a second `test-` account) to run the `lobby-approval` flow on live | The flow does not register accounts on live automatically, as the phone number could belong to a real person. Done on 14/11/2026: both variables are in `D:/runenv/verify.env`, and the `lobby-approval` flow runs on live with 0 SKIP. |
| Test UC-14 (Web Push) on a real Android device. Attempt on 21/10/2026 failed, fixed by PR #94 and #101, not retried yet | Needs a real device |
| Log in again on live after the F-004 step 2 deploy (one key per cookie) | User's session |
| Set up Task Scheduler task `MONSPORT-Maintain` to run every 30 minutes: `node D:\MON-Sport\scripts\maintain.mjs --once` (select "Run only when user is logged on") | Persistent configuration on the user's machine and requires `gh`/`gcloud` tokens in the user's keyring |

### Decided

| # | Decision | Date | Source |
|---|---|---|---|
| 81 | Remove Gemini 4 Argon from the workflow completely: Google AI Pro does not include Argon, and `agy --model gemini-4-argon-high` fails immediately (not a quota error), so `agy-run.mjs` stops the run instead of switching models. Coder: Hydrogen, then Claude. Reviewer: Neon, then Opus. Gemini models share one quota, so there is no fallback Gemini model. `ci-autofix` defaults to `gemini-4-hydrogen-medium`. Steward drops the `argon:` command. Self-planning Antigravity sessions use Orchestrator (Neon High plans, Hydrogen High executes). Headless coder receives Claude Code's plan so it still runs Hydrogen. Replaces the Argon part of rows 73, 75, 80. User's words: "also look into Orchestrator as in the screenshot and adjust the workflow", "remove argon from the workflow completely and continue". | 03/12/2026 | user |
| 80 | Steward commands on PRs drop `@agy`: the repo owner writes the model name directly at the start of the comment, followed by `:` or a newline, e.g. `carbon: review lại` or `hydrogen: sửa lỗi X`. Short names `hydrogen`, `argon`, `neon`, `carbon` run the `-high` variant; full names `gemini-4-<name>-<level>` run that exact variant. `<model>: stop` stops the steward. Normal sentences like "Neon review found …" are not commands. User's words: "for agy drop @ and write the model name directly at the top, only that change". | 29/11/2026 | user |
| 79 | Heavy steps (money, concurrency, schema, personal data, or hard bugs in the fix ladder) get an additional Reviewer pass on agy `gemini-4-carbon-high`, running in parallel with the Neon pass in the same round. Claude Code cross-checks both results in the final review. User's words: "there is also the carbon model on agy to review heavy tasks, if you hit a hard task assign carbon to review and cross-check". | 29/11/2026 | user |
| 75 | When Claude runs out of weekly tokens (over 94%), agy no longer stops: `agy-run.mjs` skips all `claude-*` models and continues on Gemini models. The agy session handles both planning and final review. Reviewer remains a fresh agy `--strong-only` session (Neon, then Argon). User's words: "fix it because when you run out of tokens I have to switch to agy to keep up with the project schedule". | 20/11/2026 | user |
| 74 | Pull requests that only change Markdown documentation for readers (`docs/en/`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, `README.md`) skip the agy Reviewer. Claude Code reads the diff and posts the final review marker. Code, CI/CD, deploy, security, `AGENTS.md`, and skills still have a Reviewer. User's words: "only things related to code like ci/cd, deploy, or security need review". | 20/11/2026 | user |
| 73 | agy `gemini-4-neon-high` acts as Reviewer (`--strong-only`: Neon, then Opus, then Argon). Claude Code only writes the plan and gives the final review before merge. agy Coder runs Hydrogen before Argon. Test: Neon re-reviewed head `adb247f` of PR #290, found the exact medium bug Opus found plus 2 real medium bugs (8 minutes vs 2 minutes). Replaces the list order in row 68. User's words: "use agy's neon to review ... prefer hydrogen over argon". | 19/11/2026 | user |
| 7 | Accept F-004 and expand: "accept F-004 (Add proposal to send OTP code to verify phone number; even if logging in or registering with Gmail, phone number must be verified, or if logging in with Zalo, verify with Zalo)". Google accounts verify phone number with OTP via SMS. Zalo accounts verify via Zalo | 23/10/2026 | user |
| 49 | Agents do not merge. Agents work up to a reviewed pull request with green checks, along with local test commands. The user runs it locally, merges if it looks good, and then CI/CD deploys. Agents fix post-deploy bugs in a new pull request. User's words: "once code and tests pass just create the pull without merging, when I run locally and it looks good I'll merge and wait for ci/cd to see if there are any bugs to fix". Release, pre-release, and staging are deferred until the user requests: "save that part for later ... Only add it when I say to use it" | 12/11/2026 | user |
| 50 | Replaces row 49. Agents auto-merge ready pull requests using `node scripts/merge.mjs <n>`, in merge order: green checks and clean review marker on the current head. `gh pr merge` remains blocked. After merging, the agent checks the deploy and live service. User's words: "auto-merge to work through the remaining PRs too, I allow everything"; selected "Allow editing settings". | 13/11/2026 | user |
| 62 | Web drops the old UI and follows the template in `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (ADR 0009). Mobile app keeps `DESIGN.md`. Buttons without a feature show "Coming soon". User's words: "wipe the old UI, use this new UI (web only), for unbuilt features when clicking the button just say coming soon". | 14/11/2026 | user |
| 65 | Web scales responsively according to rules written by the agent in `docs/en/design/2026/11/2026-11-14-web-responsive.md`. Drop the old 390px rule of `DESIGN.md` for web and the template's `@media` rules. Old question: "Must web still work at 390px width? The template only narrows to 720px". User's words: "Drop all the old rules, use your own rules without depending on the template and write that idea down". | 14/11/2026 | user |
| 67 | agy uses `gemini-4-hydrogen-high` instead of `gemini-3.8-flash-high`. User's words: "currently agy has hydrogen so use it with high effort instead of 3.8". | 14/11/2026 | user |
| 63 | New web keeps the name "MONSPORT", not "Ra Sân" from the template. User's words: "63, 64, 68, keep defaults". | 14/11/2026 | user, F-033 |
| 64 | New web uses "match", "venue" per the intake, not "kèo", "cụm sân" from the template. User's words: "63, 64, 68, keep defaults". | 14/11/2026 | user, F-033 |
| 66 | The venue owner's landing page after login is "Overview" (`/chu-san/tong-quan`). Old default was "Requests". Staff still land on "Court Schedule". User's words: "66 go to Overview page". | 14/11/2026 | user, F-033 |
| 68 | `gemini-4-hydrogen-high` takes 3.8's exact spot (end of the list) in `scripts/agy-run.mjs`. Swarm runs on Hydrogen. User's words: "63, 64, 68, keep defaults". | 14/11/2026 | user |
| 10a | "do it the current way": the admin table still counts users who created an `APP` booking, joined a match, or hosted in the week. Login count (`User.lastLoginAt`) is only a proposal, only build if the user agrees | 23/10/2026 | user, F-016 |
| 26 | Approve ADR 0008 (MCP server for AI booking and connector), update intake to add MCP to scope. Agents interpret this as an instruction to start MCP when possible. Only step 2 of the plan (tool layer, no external auth, no schema change) runs immediately, brief F-036. PAT (step 3) and OAuth (step 4) need separate briefs and `rule-review`. Still open: GPS (step 1b) and tools for venue owners and admins (row 27). User's words: "Start porting the mobile app for W1, do the cleanup, if possible build MCP, run verify-flow." | 16/11/2026 | user, ADR 0008 |

## Original words from 05/12/2026

| # | Owner words (verbatim, then in English) | Date |
|---|---|---|
| 92 | "chia ra 2 phần là en và vi, và lúc bạn làm việc chỉ đọc en và bản vi dùng hyhorgen hoặc haiku để dịch qua". In English: split the documents into an en part and a vi part. Agents read only en, and Hydrogen or Haiku translates the vi part (ADR 0010) | 05/12/2026 |

## Original words from 07/12/2026

| # | Owner words (verbatim, then in English) | Date |
|---|---|---|
| 98 | "tôi muốn chuyển BE sang rust", then "đọc rồi lên plan trước khi code, dùng agy để lên plan rồi check lại, chú ý limit tuần", then "làm bước 1 để theo kế hoạch mới". In English: move the backend to Rust. Read first and plan before code, let agy write the plan and then check it, and watch the weekly limit. Do step 1 of the new plan (ADR 0011) | 07/12/2026 |
| 99 | "các tài liệu trong doc nhớ gom theo folder và đặt theo ngày rồi gom vô folder tháng rồi năm, rồi cụ thể tài liệu đó lại loại gì rồi chia đúng folder". The owner then chose "type > year > month". In English: group the documents in folders, name each by date, put it in a month folder inside a year folder, and sort it into the folder of its type | 07/12/2026 |

## Original words from 09/12/2026

| # | Owner words (verbatim, then in English) | Date |
|---|---|---|
| 100 | "thế này đi, gom phần code cũ riêng, rust thì code riêng xong ráp vào là được, không phải thay thế chỗ cũ", then "để nestjs vào nhánh cũ không xóa là ok, lỡ có backup". In English: keep the old code apart, write Rust apart and plug it in. Keep NestJS on an old branch as a backup and do not delete it | 09/12/2026 |

## Closed row moved on 09/12/2026

Row 97 is done: the service `monsport-rs-pilot` was measured and deleted on 08/12/2026.

| # | Câu hỏi | Mặc định đang chạy | Chặn | Nguồn |
|---|---|---|---|---|
| 97 | Cho tạo tạm service riêng tư `monsport-rs-pilot` (`--no-allow-unauthenticated`) ở bước 5 để đo cold start và RAM của Rust, rồi xóa trong tuần đó? | Có | Bước 5 | ADR 0011 |

## Lưu trữ ngày 22/12/2026 (dòng 101 thay)

Lời gốc: "Giờ chỉ cần thay đổi rust chỗ lâu thôi, kế hoạch thay đổi nha".

| 93 | Làm bản thử Rust (bước 1 đến 5 của kế hoạch Rust) trước brief F-045, hay làm F-045 trước? | Bản thử Rust trước, trừ khi đã có ngày thử nghiệm thật (dòng 2) | Không | ADR 0011 |
| 94 | Sau khi bỏ NestJS (bước 16), giữ tên `apps/api-rs` hay đổi lại thành `apps/api`? | Dùng `apps/api-rs` khi chạy song song, đổi lại `apps/api` ở bước 16 | Không | ADR 0011 |
| 95 | Sau bước 16, `packages/shared` vẫn viết tay (có test đối chiếu với Rust), hay sinh kiểu TypeScript từ OpenAPI của Rust? | Viết tay, có test đối chiếu trong `harness/contract-parity/` | Không | ADR 0011 |
| 96 | Hạ Cloud Run từ `--memory=512Mi` xuống `--memory=256Mi` sau khi chỉ còn Rust (bước 15)? | Hạ, nếu số đo ở bước 5 cho RSS `<= 128 MiB` khi có tải | Bước 15 | ADR 0011 |
| 100 | Không xóa hẳn NestJS. Ở bước 16, giữ code cũ trên nhánh `archive/nestjs-api` kèm tag để làm backup, rồi mới gỡ khỏi `main`. Code Rust nằm riêng, ráp với NestJS qua proxy | 09/12/2026 |
| 98 | Chuyển backend sang Rust (Axum + SQLx) theo cách strangler: Rust chạy cạnh NestJS trên cùng database, chuyển từng module. Làm bản thử (bước 1 đến 5) trước, rồi xét cổng đi tiếp hay dừng (ADR 0011) | 07/12/2026 |

## Lưu trữ ngày 22/12/2026 (dòng 103 thay)

Lời gốc: "Đồng ý hết" (bỏ `ci-autofix`, `maintain.mjs` và `agent-parity`); "Bỏ" (bỏ `ci-autofix` và tác vụ Task Scheduler).

| # | Quyết định | Mặc định | Chặn | Nguồn |
|---|---|---|---|---|
| 80 | Lệnh cho steward trên PR: ghi tên model ở đầu comment, rồi `:` hoặc xuống dòng, ví dụ `carbon: review lại`. Tên ngắn `hydrogen`, `neon`, `carbon` chạy bản `-high`. Tên đầy đủ `gemini-4-<tên>-<mức>` chạy đúng bản đó. `<model>: stop` dừng steward | 29/11/2026 |
