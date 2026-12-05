# V2 Plan (web first)

Status (03/12/2026): the V2 intake is at [intake-monsport-v2.md](../requirements/intake-monsport-v2.md), status `proposed`, waiting for your approval (`HUMAN_DECISIONS.md`, row 54). Web W1 to W5 are merged (F-028 to F-032, PR #244). W7 is done (F-036 to F-038). Still open: W6 waiting for your approval. Port to app: W1 (F-035), W4 (F-039), W2 (F-040), W3 (F-041), and W5 (F-042) are done. Every V2 step except W6 is on the app.

The initial plan was the Planner's draft on 10/11/2026. The source of truth remains [intake V1](../requirements/intake-monsport-v1.md) (ADR 0002) for everything V2 does not change.

## Principles

- Build web first. The mobile app receives a feature only after the web version of that feature runs stably.
- V1 is not fully closed. F-004 step 4, F-018, testing Web Push on Android, and real-world testing are still waiting for you. V2 must not break these parts.
- The V2 intake (`docs/en/requirements/intake-monsport-v2.md`) is written. Each assumption is recorded in the "Assumptions" section of that file.
- When touching money, concurrency, schema, or personal data, use the strongest model and the `rule-review` skill (`AGENTS.md`).

## Proposed Scope

Every item is taken from the "Out of scope" table of the V1 intake. The "Reason cut" column records why V1 dropped that item.

| # | Feature | Reason cut in V1 | Schema change | Risk |
|---|---|---|---|---|
| W1 | Waitlist and host approval for match joiners | Cut B1: 3–4 days, extra statuses | Yes: match member status | Concurrency on slots. Changes BR-15 and BR-18 |
| W2 | Weekly recurring booking | Cut B3: 3 days. Venue owners enter each session by hand | Yes: booking series | Multiple sessions under the `Court` lock (BR-6). Price saved at booking time |
| W3 | Venue owner staff accounts | "Add later if needed" | Yes: roles and venue links | Access permissions. Personal data |
| W4 | Player skill level | "Not needed yet" | Yes: one field and filter | Low. Needs W1 to be meaningful when approving match joiners |
| W5 | Reputation score | Cut B2: 3 days | Yes: events and score | Needs W1 (leaving match, no-show). Needs scoring rules from you |
| W6 | In-app payment | "First version only needs to work" | Yes | Money and legal. Needs an ADR, provider, and your approval |
| W7 | MCP for AI court booking | Not in V1 intake | Yes: tokens and OAuth clients | Done: ADR 0008 approved, F-036 to F-038 running on live. Project owner connected claude.ai on 19/11/2026 |

Small web items, done when convenient (current running defaults, `HUMAN_DECISIONS.md`):

- Row 33: reason when a venue owner rejects. Changes schema and notifications.
- Row 39: booked hours and occupancy rate of each court.
- Row 40: "All venues" item with total revenue for venue owners who have multiple venues.

## Proposed Order

1. **W1 first.** The lobby is the social part of the product, and V1 cut it only for time. No money involved. Both W4 and W5 need W1.
2. **W2.** Venue owners have to enter each session by hand. This is the most repetitive task for venue owners.
3. **W3.** Needed when a venue owner has court attendants.
4. **W4, then W5.** Needs W1 done. W5 needs you to finalize the scoring rules.
5. **W7** is done (F-036 to F-038). **W6** starts only when you approve. Agents do not code W6 without approval.

Each feature is split into steps following the `feat/<issue>-<step>-<slug>` convention: schema and contract, API, web screens, `verify-flow` flow. Brief numbers start from F-028.

## Mobile App Debt (noted, not yet fixed)

Five low-severity QA bugs remain open. They do not block launch. Fix them only when porting V2 features to the app, or when you request.

| Bug | Screen | Remaining work |
|---|---|---|
| F-022 D-8 | Lobby | Add "Join match" and "Leave match" steps (BR-15, BR-18) to `mobile-lobby.mjs`. Needs a second test account (`test-…`) |
| F-025 D-8 | Court schedule | The post-save notice only appears above the court rows. Scroll to the notice, or use a toast (`ScheduleScreen.tsx:402-416`) |
| F-026 D-6 | Revenue | Daily revenue is unreadable on a phone. Tap a bar to show the amount (`RevenueChart.tsx`) |
| F-026 D-7 | Revenue | The empty state does not state the next action: "Contact admin to create a venue" and "No revenue in this period yet" (`RevenueScreen.tsx`) |
| F-026 D-8 | Revenue | `ADMIN` opening `/app/chu-san/doanh-thu` sees a blank page. Redirect to `/app/` like `USER` (`RevenueScreen.tsx:274`) |

The "User-only tasks" section and rows 11, 45, 46 of `HUMAN_DECISIONS.md` remain unchanged.

## Current Workflow

The current process is in `AGENTS.md` and the `agent-workflow` skill. Rows 50, 73, and 81 of `HUMAN_DECISIONS.md` record the decisions. On 10/11/2026 this plan recorded a different process (Opus plans, stacking unmerged pull requests, CI on the `monsport-wsl` runner). That process has changed.

- **Roles.** Claude Code plans and gives the final review. Agy `gemini-4-neon-high` is the Reviewer. Agy codes, Hydrogen first. When out of quota, use the Claude model per `agent-workflow`.
- **Local gate.** Each step must pass `pnpm check`. Steps that change screens also run `verify-flow` locally before creating a pull request.
- **Pull request.** Each step has one `feat/<issue>-<step>-<slug>` branch and one pull request. A step that depends on an unmerged step branches from that step's branch.
- **Merge.** Agents merge ready pull requests with `node scripts/merge.mjs <n>`, in order. The script refuses when a check is red or the review marker is missing.
- **CI.** CI runs on `ubuntu-latest` since 19/11/2026. The `monsport-wsl` runner has been removed.
- **Keep all "Never" rules.** Never push to `main`, never merge when checks are red, never weaken `pnpm check`.

## Next Steps

The old steps 1 to 3 are done: the plan has been reviewed, the V2 intake has been written (`proposed`), and briefs F-028 to F-032 exist.

1. You approve the V2 intake (`HUMAN_DECISIONS.md`, row 54). W6 waits on this step.
2. Keep the small web items and the low-severity mobile app bugs in `PROGRESS.md`.
