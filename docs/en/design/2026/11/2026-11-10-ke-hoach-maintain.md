---
style: ste80
lang: en
---

# Plan: Maintain phase (autonomous monitoring loop)

Superseded 2026-12-22: the owner removed `scripts/maintain.mjs`, because no task ran it. Only the section "Gaps for SLO calculation" is still used, by the skill `sre-ops`.

Status: approved, 2026-11-10. The project owner approved the plan and the order of the 4 phases ("Duyệt, merge"). Phase 1 starts after the F-028 PR chain merges.

Status (2026-12-03): phase 1 is complete (PR #316): `scripts/maintain.mjs`, `scripts/maintain-bands.json`, `scripts/check-log.mjs`, and the tests. Phase 2 (`chore/maintain-diagnose`), phase 3, and phase 4 remain open. The questions in the "Open items" section moved into `HUMAN_DECISIONS.md`: row 76 (`ANTHROPIC_API_KEY`), row 77 (Telegram), and the row for the Task Scheduler task `MONSPORT-Maintain`.

Source: user, 2026-11-10 ("Lập kế hoạch"), after comparing the repo against the 6 stages of the playbook. Reference: [The AI-native SDLC playbook](https://claude.com/blog/the-ai-native-sdlc-playbook), sections "Stage 6 – Maintain" and "Recurring codebase scans".

## Goal

The repo already has Plan, Design, Build, Test, and Deploy. Maintain is missing. Nothing monitors CI and live after deploy.

Required outcomes:

- A failure in CI or on live automatically creates a finding with evidence. Nobody has to trigger this.
- Findings enter a triage queue. The project owner chooses to fix now, schedule, or dismiss.
- A selected finding goes through the same workflow as any other work: a `fix/<slug>` branch, a PR, and a Reviewer. The agent merges with `node scripts/merge.mjs <n>` (`HUMAN_DECISIONS.md` row 50).

## Current state (2026-11-10)

| Source | Data |
|---|---|
| CI (`gh run list --workflow ci --limit 200`) | 182 pass, 6 fail, 12 cancel. 5 of the 6 failures were on PR branches. 7 runs needed a rerun |
| Commit hook | `AC-31` (`google-auth.e2e.test.ts`) and `AC-9` (`VenueScreen.test.tsx`) failed multiple times on 2026-11-10. `scripts/check.mjs` does not save results, so there are no metrics |
| Live | `deploy.yml` checks `/api/health` right after deploy and rolls back on failure. After that, nothing monitors it. `gcloud logging read` on the dev machine reads Cloud Run logs. There were no 5xx responses in the past 7 days |
| Existing pattern | `scripts/ci-autofix.mjs` is the steward for PRs labeled `agent-autofix` (issue #321). Each turn it does one task in order: `<model>: stop`, `<model>: <request>` commands (for example `carbon: review lại`), merge conflicts, red CI, and high or medium Reviewer findings. Decision rules live in `scripts/steward-rules.mjs`. It runs the agent in a separate worktree, strips tokens from the environment, forbids `.skip`, and forbids editing `.github/`, `scripts/`, and `harness/` |
| Permissions | GitHub only has GCP variables and no Anthropic secret. The dev machine has `claude`, `gh`, and `gcloud` logged in |

## Decisions (Assumptions)

| Item | Decision | Reason |
|---|---|---|
| Runtime location | Task Scheduler on the dev machine, like `ci-autofix` and usage guard | No new GitHub secret is needed. `claude`, `gh`, and `gcloud` are already logged in. When `ANTHROPIC_API_KEY` is on GitHub, move to a `schedule` workflow |
| Detection | Deterministic script `scripts/maintain.mjs`. The script does not call a model | Playbook: detection is always deterministic. A model only runs after a threshold is exceeded |
| Thresholds | Absolute thresholds in `scripts/maintain-bands.json`. After 30 days of data, consider mean and standard deviation (σ) | Small sample size: 6 failures out of 200, and live only has demo data. σ on small numbers produces many false positives |
| Threshold format | JSON, not YAML | The repo has no YAML parser library. Do not add dependencies |
| Triage queue | GitHub issue with label `maintain`, using template `.github/ISSUE_TEMPLATE/maintain-finding.md` | Intake is the source of truth (ADR 0002). A finding is smaller than an intake. Issues are already where a brief starts |
| Issue template | Sections from `intent.md` in the playbook: Problem, Evidence, Proposed outcome, Affected parts, Constraints, Open questions | Agents and humans can read the same template |
| Deduplication | Each key (metric + test name or path) has only one open issue. Later breaches add a comment to that issue | One flaky test must not open 10 issues |
| Models | Detection: no model. Diagnosis: Sonnet in `--permission-mode plan` (read-only). Fix: coder order from `agent-workflow`. A finding about money, concurrency, schema, or personal data: Opus plans and reviews | Per the user's model split on 2026-11-10 and `AGENTS.md` |
| Notifications | GitHub sends email when a new issue opens. Add no other channel in phase 1 | No new configuration needed |

Agents never do the following in the Maintain loop:

- Add `.skip`, `.only`, or `.todo` to a test to "quarantine" a flaky test. This weakens `pnpm check`.
- Edit CI, hooks, `scripts/`, or `harness/` in an automated PR.
- Roll back live, change Cloud Run traffic, or push to `main`.
- Put phone numbers, names, query strings, or request bodies into issues or logs (`REVIEW.md`, Law 91/2025).

## Metrics and action levels

| Metric | What it measures | Source |
|---|---|---|
| `main_fail` | Number of failed `ci` runs on `main` (`push` event) in 7 days. Excludes PRs: a red PR is normal. Excludes cancelled runs | `gh run list --workflow ci --branch main --event push --json conclusion,createdAt` |
| `flaky_test` | Number of times a test fails and then passes on the same code content, in 7 days | CI: runs with `attempt > 1` and a final passing result. Read the test name from the first attempt using `gh run view <id> --attempt 1 --log-failed`. Hook: the log file of `scripts/check-log.mjs`. The key for each run is the code tree hash (temporary index, `git add -A`, `git write-tree`), not HEAD. Count only when one failure and one pass share the same hash |
| `live_5xx` | Number of 5xx responses from the `monsport` service in 1 hour | Cloud Logging REST API (`entries:list`) via `fetch`, with a token from `gcloud auth print-access-token`. Do not pass a filter containing `>` on the command line: on Windows `gcloud` is `gcloud.cmd`, and cmd.exe treats `>` as redirection |
| `live_health` | `/api/health` does not return 200 in 2 consecutive checks, 30 seconds apart, within the same run | `fetch` to the service URL. Read the URL from `gcloud run services describe monsport --region asia-southeast1 --format="value(status.url)"` |

Each metric has three levels:

1. **log**: the script writes a JSON line to `%LOCALAPPDATA%/monsport/maintain.jsonl`.
2. **diagnose**: the script opens an issue, or adds a comment to an open issue with the same key. From phase 2, Sonnet diagnoses before the script opens the issue.
3. **propose**: only in phase 3 and only for `flaky_test`. The agent opens a `fix/<slug>` PR to fix the root cause. The PR goes through a Reviewer like any other PR.

Initial `scripts/maintain-bands.json` (`null` means the metric does not have that level):

```json
{
  "main_fail": { "window": "7d", "log": 1, "diagnose": 2, "propose": null },
  "flaky_test": { "window": "7d", "log": 1, "diagnose": 2, "propose": 3 },
  "live_5xx": { "window": "1h", "log": 1, "diagnose": 5, "propose": null },
  "live_health": { "window": "2 checks", "log": null, "diagnose": 1, "propose": null }
}
```

## Phases

Each phase is a separate `chore/<slug>` PR with a Reviewer. Write tests before code.

### Phase 1: detection and issue creation (`chore/maintain-detect`)

| File | Change |
|---|---|
| `harness/maintain.test.mjs` | New tests. Correct level for values and thresholds. Deduplication key. Issue body has all 6 sections and no phone numbers or query strings. `--dry-run` does not call `gh issue create`. On Windows, no argument passes through cmd.exe |
| `scripts/maintain.mjs` | New script. Flags `--dry-run` and `--once`. First run creates labels `maintain`, `maintain-dismissed`, and `maintain-fix` via `gh label create <label> --force`. Reads the 4 metrics, compares against thresholds, writes logs, and opens or comments on issues |
| `scripts/maintain-bands.json` | New file, contents shown above |
| `harness/check-log.test.mjs` | New tests for `scripts/check-log.mjs`: correct log line, key is code tree hash, does not write when `CI` is set, file write errors do not change the result |
| `scripts/check-log.mjs` | New module. Builds and writes a JSON line: timestamp, code tree hash, failed step, failed test name. Does not write when `CI` is set. Path: `MONSPORT_CHECK_LOG` variable, otherwise `LOCALAPPDATA`, then `HOME`, like `ci-autofix.mjs`. All file write errors are inside try/catch. In `pre-commit`, git sets `GIT_INDEX_FILE`, so the module uses a separate temporary index to compute the hash. Extracts failed test names from vitest output: check this format before writing the parser |
| `scripts/check.mjs` | Calls `check-log.mjs` once at the end. Check result and exit code do not change |
| `.github/ISSUE_TEMPLATE/maintain-finding.md` | New template, 6 sections |
| `package.json` | Add `"maintain": "node scripts/maintain.mjs"` |
| `AGENTS.md` | Add a `pnpm maintain` line to the Commands section |
| `.agents/skills/agent-workflow/SKILL.md` | Add a "Maintain" section: how to triage a `maintain` issue. When fixed, add a regression test with the issue number in its name |
| `PROGRESS.md`, `HUMAN_DECISIONS.md` | Add the next step, and the "install Task Scheduler task" row to the "User-only tasks" section |

User step after the PR merges: create the Task Scheduler task `MONSPORT-Maintain`, running every 30 minutes: `node D:\MON-Sport\scripts\maintain.mjs --once`. The agent does not create this task because it is a persistent configuration on the user's machine.

### Phase 2: diagnosis with Sonnet (`chore/maintain-diagnose`)

- At the diagnose level, the script runs `claude -p --model sonnet --permission-mode plan` with the metric evidence.
- The prompt lives in `scripts/maintain-prompt.md`. The response follows the 6 sections of the issue template.
- Each key is diagnosed at most once per day to keep costs low.
- The `claude` environment has no `GH_TOKEN` and no `GOOGLE_APPLICATION_CREDENTIALS`. The script reuses `agentEnv` from `ci-autofix.mjs`. The script opens the issue; the model does not.
- The model receives only evidence filtered by the script: status codes, paths without query strings, counts, and test names. The model does not receive raw Cloud Logging `jsonPayload`.
- The script reruns the phase 1 phone number and query string filter on the model's response before posting.
- Check before merge: `claude -p --permission-mode plan` exits cleanly without needing an `ExitPlanMode` step.

### Phase 3: propose fixes for flaky tests (`chore/maintain-propose`)

- The propose level of `flaky_test` adds the `maintain-fix` label to the issue.
- A new mode in `ci-autofix.mjs` reads that label. It reuses the separate worktree, `PROTECTED`, `CHEATS`, and the 2-attempt limit.
- The agent opens a `fix/<slug>` PR. The PR goes through a Reviewer. The agent merges with `node scripts/merge.mjs <n>` (`HUMAN_DECISIONS.md` row 50).

### Phase 4: weekly recurring scan (`chore/maintain-weekly-scan`)

Once a week, the script opens a summary `maintain` issue:

- `pnpm audit --prod`: high or higher severity vulnerabilities.
- `@map.md` on `main` is stale (`pnpm map` produces different output).
- Number of deferred low-severity findings in `PROGRESS.md` and `docs/en/qa/`.

## Measuring results

| Indicator | How to measure |
|---|---|
| Leading | Time from threshold breach (`maintain.jsonl`) until the issue opens |
| Lagging | Share of `maintain` issues closed by a merged PR. Number of new issues with the same key as a closed issue: this number must drop |

When the project owner closes an issue with the `maintain-dismissed` label, the agent reviews that metric's threshold in the next edit.

## Gaps for SLO calculation (2026-11-29)

Phase 1 only alerts on threshold breaches. It is not yet enough to calculate an SLI or SLO, for 5 reasons:

- `live_5xx` only counts 5xx errors. The script does not count total requests, so there is no error rate. It reads at most 100 entries and does not paginate.
- No latency. No code reads `httpRequest.latency` or the `run.googleapis.com/request_latencies` metric. `apps/api` has no request interceptor or logger.
- No SLO target, error budget, or burn rate. `maintain-bands.json` only holds instantaneous thresholds.
- Not continuous. The script runs on the dev machine, and `.github/workflows` has no `schedule`.
- `maintain.jsonl` only records threshold breaches. It does not keep a history of passing checks.

## Risks

| Risk | Mitigation |
|---|---|
| Dev machine off or asleep: no monitoring | Accepted in phase 1. Move to a `schedule` workflow on GitHub once `ANTHROPIC_API_KEY` is available |
| Too many false positives | Absolute thresholds, deduplication key, `maintain-dismissed` label |
| Cloud Run logs contain personal data | Issues only record status codes, paths without query strings, and counts. No request body is logged. Phase 1 tests verify this |
| Agent weakens checks to "fix" a flaky test | `CHEATS` and `PROTECTED` in `ci-autofix.mjs`, plus the Reviewer |
| `gcloud auth print-access-token` token leaks into logs | The script keeps the token in memory. It never writes the token to `maintain.jsonl`, issues, or output |
| Model cost | No model at the log level. Diagnosis runs at most once per key per day |
| Conflicts with unmerged F-028 PRs | Order: merge the F-028 PR chain first, then start phase 1 |

## Open items

The questions below have moved into `HUMAN_DECISIONS.md` (row 76, row 77, and the Task Scheduler row). This table is kept for history.

| Question | Owner | Blocking |
|---|---|---|
| Approve this plan and the order of the 4 phases. Decided on 2026-11-10: "Duyệt, merge" | Project owner | No |
| Install the Task Scheduler task `MONSPORT-Maintain` after phase 1 merges. Select "Run only when user is logged on" because the `gh` token is in the user's keyring | Project owner | Phase 1 live execution |
| Add `ANTHROPIC_API_KEY` to GitHub to run in the cloud | Project owner | No. Defaults to running on the dev machine |
| Besides GitHub email, is Telegram notification needed | Project owner | No |

Phase 1 has started, and these questions have moved into `HUMAN_DECISIONS.md`.
