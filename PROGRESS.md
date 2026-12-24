# Progress

This file holds what git and the tests cannot show. Rewrite it in place when the next step changes. Done features are in `COMPLETED.md`. Decisions that need the user are in `HUMAN_DECISIONS.md`. History is in git. Updated: 2026-12-24. The agent workflow and the models are in `AGENTS.md`, `.agents/skills/agent-workflow/SKILL.md`, and `HUMAN_DECISIONS.md` row 81.

## Current state

- `main` holds the intake (ADR 0002), the requirements documents (glossary, BR-1 to BR-60, UC-1 to UC-17, UC-19, UC-20 (no UC-18), data dictionary, models), the agent roles, the workflow, and the issue and PR templates.
- The done features are in `COMPLETED.md`: F-002 to F-027 (V1 web and app), F-028 to F-032 (V2 web, W1 to W5), F-033 and F-034 (the new web UI), F-035 (app host approval), F-036 to F-038 (MCP, W7), and F-039 to F-042 (app ports of W2 to W5). The owner connected claude.ai to the live MCP on 2026-11-19.
- Live at https://monsport-774323404592.asia-southeast1.run.app (Cloud Run + Cloud SQL, demo seed data). Cold start and caching: `docs/en/van-hanh/2026/12/2026-12-23-cold-start-and-caching.md`; when real customers start, turn on one always-on instance (costs money). General rate limiting is an open gap, not decided by the owner. The deploy, the CI rules, the backups, and the runner history are in `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`.
- Local development uses its own Postgres 18 cluster on `localhost:55432` (`pnpm db:start`, data in `%LOCALAPPDATA%/monsport/pgdata`). Start it again after a reboot. The cluster runs `Asia/Bangkok`, so `PrismaService` sets `TimeZone=UTC` on each connection (Cloud SQL runs UTC). `monsport_dev` needs `prisma migrate reset` before it takes the F-003 and F-006 migrations; the reset deletes its data, so the agent left it. `monsport_preview` holds the seed data and every migration.
- The usage guard (`D:/REPO_GITHUB_TRY/usage-guard`) pauses at 95% of the 5-hour window, stops new work at 90% of the week, and stops at 94%. At the reset, a scheduled `claude -p "tiếp tục làm"` continues the work. A desktop session writes `state.json` from `get_usage`.

## Decisions settled on 2026-10-16

- `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md` is the source of truth (ADR 0002).
- The stack: NestJS 12, React 19 + Vite 8, PostgreSQL (18 locally and in CI), Prisma 7 from pull request 1, Zod 4, SSE for real-time updates.
- The backend moves to Rust in full (ADR 0011, amendment of 2026-12-24; row 104). Documents live at `docs/en/<type>/<YYYY>/<MM>/<YYYY-MM-DD>-<slug>.md` (row 99).
- The API is ESM and builds with SWC, because Nest needs decorator metadata. `packages/shared` ships TypeScript source.

## Waiting for the owner

- F-004 step 4 (live): the Google sign-in code and the eSMS adapter (`apps/api/src/modules/otp/otp-sender.ts`) are built. Choose the SMS provider, register a brandname, do the Google console steps of the brief, then send the client ID. Then brief F-018 (Zalo, OTP over ZNS). Web Push (F-014) is not done until an Android phone passes.
- V2: the intake `docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md` stays `proposed` until the owner accepts it (`HUMAN_DECISIONS.md` row 54). W6 (payment) does not start before that. Defaults that wait for the owner: rows 54 to 61, and 69 to 72.
- Legal launch audit (`docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, 2026-12-03): 5 of 26 applicable criteria met. The real trial waits for `HUMAN_DECISIONS.md` rows 82 to 88 (legal entity, Bộ Công Thương registration, data location, lawyer). Agents can write briefs F-043 to F-050 from that report, F-043 first.
- `verify-flow` on live: the owner runs it with the accounts in `D:/runenv/verify.env`; an agent never signs in to the live service with a password. Last live runs: web V2 on 2026-11-14 (`952c5f7`, 24 PASS), F-033 on 2026-11-14 (`60100fa`; `/` at 390px fixed in PR #251), `web-responsive` on `58d05c2` (15 PASS). The admin routes need `VERIFY_ADMIN_PHONE` and `VERIFY_ADMIN_PASSWORD`.

## Next step for agents

00b. Token savings (owner OK 2026-12-22, "phần 4"): `scripts/pr-open.mjs` opens the draft PR with the attribution lines and the Allowed paths built from the diff. `scripts/review-post.mjs` posts the Reviewer output in full with the marker. The Reader work (mass reading) goes to agy plan mode. The mobile build and the CI mobile flow are off (`apps/mobile` code stays; turn them on when the web version runs stable).
00. Rust (row 104): the full migration runs again on the local branch `feat/rust-full-migration`. Steps 1 to 10 are in; `deploy.yml` lists the ported routes in `RUST_ROUTES`. With `/api/matches` there, Rust holds the `LISTEN lobby` connection and NestJS admits no lobby stream. Next: step 11 of `docs/en/design/2026/12/2026-12-07-rust-migration-plan.md`. Claude models only, one push at the end. Keep NestJS on a backup branch or tag before step 16. Open NestJS bug (found in step 9): a booking with a start after year 9999 UTC (`9999-12-31T22:00:00-23:00`) is stored, then every list that holds it answers 500. Bound the year in `packages/shared` and in Rust.

0. F-043 steps 1 to 3 merged (web pages live). Step 4 (app pages) waits until the web pages run stable live (`docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`, web first). F-044 steps 1 and 2 merged (web consent gate). Step 3 (app gate) waits until the web gate runs stable live. Next: brief F-045 (self-service account deletion and data download) per `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`. Follow-up: `CreateStaffRequest` still requires `consent: true`, but the API ignores it since F-044. Drop the field and the owner's checkbox in a later step.

00a. Harness unhobbling (owner OK 2026-12-10 on all 5 items): batch 1 (#370) and batch 2 (swarm, tester, small edits direct) done. Batch 3: Stop hook removed (git hook and CI still run `pnpm check`). Batch 4: Reviewer tiers, no Carbon. Batch 5: read order, 20 non-blocking rows archived. Harness unhobbling done. Batch 6 (owner OK 2026-12-22): dead `--hook` mode of `pnpm check`, `multi-agent-modes.md`, and the model climb of the fix ladder removed.

1. App port of W2 to W5 is done: F-039, F-040, F-041, and F-042 (reputation). Next app work comes from the open lows below or from the owner.
2. Open lows: deferred mobile lows F-022 D-8, F-023 D-1 (waits for question 2), F-025 D-8, F-026 D-6 to D-8; dedicated `MatchPlayer.requestedAt` schema slice for the PR #315 round-2 cross-week `ACTIVE` (week 1) -> `LEFT` (week 2) -> `PENDING` (week 2) active-user edge case; index review of 2026-12-05 (PR #352, PR #353): add `CHECK ("endAt" - "startAt" <= interval '24 hours')` on `Booking`, because `overlapWhere` relies on it; index `Venue("ownerId")` and `OAuthRequest("userId")`; widen `Booking(courtId, status)` to `(courtId, status, startAt)` and `Booking(createdById)` to `(createdById, createdAt)` to drop a sort. Keep `Match_hostId_idx`: no query filters on it, but it serves the foreign key `Match_hostId_fkey` when a `User` row is deleted.
3. Harness: `scripts/merge.mjs` applies `.github/approval-policy.json` from the base branch, in `observe` mode until the owner answers `HUMAN_DECISIONS.md` row 78. The PR steward (`ci-autofix`) and `maintain.mjs` were removed on 2026-12-22 (row 103).
4. Security follow-ups (baseline, audit run-1 and run-2, branch protection, pinned Actions, and IDOR tests in `COMPLETED.md`): review the monthly Dependabot pull request for Actions like any other. Strix is not used (owner, 2026-11-20).
5. Web UI rules: `docs/en/design/2026/11/2026-11-14-web-ui-v3/` gives the look, `docs/en/design/2026/11/2026-11-14-web-responsive.md` the layout by width, and `DESIGN.md` is for `apps/mobile` only. A control with no feature shows "Sắp ra mắt" and needs an intake change and a brief. Source files stay at 300 lines or fewer (`harness/source-size.test.mjs`).
