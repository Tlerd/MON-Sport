---
name: agent-workflow
description: Roles, branch names, review rounds, the merge, and the deploy check of the MONSPORT agent workflow. Use before you plan a brief step, pick a coder, open or review a pull request, handle a finding still open after 2 rounds, merge a pull request, or check a deploy.
---

Read this before you plan a step, open a pull request, review, or merge a pull request.

Paths such as `scripts/agy-run.mjs` and `scripts/merge.mjs` are from the repo root. `references/` is next to this file.

## Roles

`AGENTS.md`, section "Agent roles", defines the roles. This file adds the coder order and the fallbacks.

Coder order: run `node scripts/agy-run.mjs --check-usage`, then `node scripts/agy-run.mjs --mode accept-edits -p "<plan>"` (the default agy list starts with `gemini-4-hydrogen-high`, then the Claude models). The coder gets your plan, so it runs on Hydrogen, not on Orchestrator: a second planning pass would spend the Neon quota that the Reviewer needs. Exit code 4 means every agy model is out of quota. Then use the subagent `backend` or `frontend` (Sonnet). When Sonnet is out of quota, run it with `model: haiku`.

The agy terminal sandbox can have no Node (`docs/known-issues.md`, "agy cannot run `node`"). Then agy is a file-only coder: tell it in the task to run no command, and run `pnpm map`, `pnpm check`, and `verify-flow` yourself after each run. Send each failure back in a new run. Never turn the sandbox off and never tell agy to bypass it.

Claude Code runs a subagent on the `model` in its `.claude/agents/` file, unless the call sets `model`, or on the session model when neither sets one. One coder does a step. Run `backend` and `frontend` together only when the contract in `packages/shared` is on the branch and their paths do not overlap. Then run `tester`, then a Reviewer round (below). The `qa` agent lists questions for the owner after the last step. `deployer` checks a deploy.

Specialist subagents read their skill in `.agents/skills/` first. `db-engineer` (`db-migration-safety`) reviews a schema or migration change. `security-auditor` (`security-scan`) reviews a change to auth, tokens, logs, or personal data. Run them beside the Reviewer round of such a step; their findings join that round, and they never replace the Reviewer. `sre` (`sre-ops`) triages a `maintain` issue or an incident (section "Maintain").

## Domain departments

When a brief or plan decides a rule from law, tax, money, personal data, or a security control, the Planner first asks the matching user-level department: `dept-legal`, `dept-tax-accounting`, or `dept-security-privacy`. Use the Claude Code subagent. The agy skill of the same name is the fallback. The source, the scripts, and the saved answers (`memos/`) are in `D:\AI-Departments` (`README.md`).

1. Run `node D:\AI-Departments\install.mjs --check` and `node D:\AI-Departments\stale.mjs`. Reuse a memo only when its question and every `facts_*` line match, and it is not due. When `--check` fails, run `node D:\AI-Departments\install.mjs` first.
2. Otherwise send a fact sheet from the intake (legal form of the operator, users' country, data location, money flow, personal data, public features) and at most 5 questions. A department reads no repo file and never edits.
3. Save the answer to a file in the system temp folder, not in the repo, and run `node D:\AI-Departments\verify-quotes.mjs <file>`. Drop each requirement marked `NOT FOUND`, `DEAD URL`, `REDIRECT`, `BLOCKED`, or `NO CITATION`. A requirement marked `UNREADABLE` counts as UNSETTLED until you open the page. When a YES or NO verdict loses every requirement that supports it, or a `SCHEMA` line names its question, treat that verdict as UNSETTLED and re-ask.
4. Write one memo for each checked question in `D:\AI-Departments\memos\` (`memos/README.md`), and commit it in that repo.
5. Put each YES or NO verdict, with its article, quote, and URL, in the brief's "Research" table and the `Source` column of the business rule. Put each DEPENDS or UNSETTLED point under "Open questions" (`brief-questions`, step 3), with the department's safe default, its cited articles and URLs, and the memo path.
6. `BLOCK_SHIP` stops the blocked part: add a row to `HUMAN_DECISIONS.md`, and build the other parts. `SHIP_WITH_DEFAULT`, whatever the verdict, and each "Human sign-off" point also get a row, with the safe default as the agents' default. A Reviewer finding on a shipped `BLOCK_SHIP` part is closed only by the owner's answer, never by `review-accepted` after 2 rounds: leave that pull request open.
7. When the subagent is out of quota, run it again with `model: sonnet`. When no department can run (CI, a cloud agent, no quota), write "no department source" in the brief's "Research" table, in the `Source` column of the business rule, and in any `HUMAN_DECISIONS.md` row you add, and add "re-ask <department>: <question>" to `PROGRESS.md`. The Reviewer rates a missing source medium (`REVIEW.md`).

## Swarm step (agy Hydrogen)

When a change to a shared part (`packages/shared`, `packages/client`, a shared component or hook) needs edits at many call sites, read `references/swarm.md` before you pick the coder.

## Multi-agent modes (agy)

Before you use `/boost`, `/swarm`, `/teamwork`, or `/run-workflow`, read `references/multi-agent-modes.md`. It says which mode fits which task, and which mode never runs unattended.

## Fix ladder

When `pnpm check` fails after the coder says the step is done, or a Reviewer round leaves a finding of medium or higher, read `references/fix-ladder.md`. It holds the rungs, the attempts, and when to stop.

## Reviewer rounds

A Reviewer round runs `node scripts/agy-run.mjs --strong-only --mode plan --print-timeout 30m -p "You are the Reviewer in AGENTS.md. Read REVIEW.md first. Read only: do not edit, commit, or push. Review <brief file, pull request #n, or git diff <base>..<head>>. List findings as: severity | file:line | problem | fix. Start with a count by severity. End with the REVIEW.md marker line for <head sha>."` in the background. It tries Neon, then Opus. Exit 4: use the `reviewer` subagent. The session model then gives the last review: it checks each finding against the code, drops a wrong one with the reason, and posts the review comment with the marker.

A heavy step (money, concurrency, the schema, personal data, or a hard failure of the fix ladder) also gets a Carbon pass in each round (`HUMAN_DECISIONS.md`, row 79). Run the same command with `AGY_REVIEW_MODELS=gemini-4-carbon-high` in front, at the same time as the Neon pass, on the same head. In PowerShell: `$env:AGY_REVIEW_MODELS='gemini-4-carbon-high'; node scripts/agy-run.mjs <same args>; $c=$LASTEXITCODE; Remove-Item Env:AGY_REVIEW_MODELS; exit $c`. The Neon pass and the Carbon pass on one head are one round. The last review keeps each finding that the code confirms, whichever pass found it, and posts one comment with one marker. Exit 4 on Carbon: in Claude Code, run the `reviewer` subagent instead. In Antigravity, go on with the Neon pass and write in the pull request that Carbon was out of quota.

## Steps

1. Run skill `brief-questions` on the concept. Write the brief with skill `feature-brief`. A Reviewer checks it. It is accepted when no finding of medium or higher is open.
2. Open one issue from `.github/ISSUE_TEMPLATE/feature.md`, label `enhancement`, linking the brief.
3. One branch per step from `main`: `feat/<issue>-<step>-<slug>`, for example `feat/12-1-booking-schema`. When the step needs an earlier step that is not merged yet, branch from that step's branch instead.
4. One pull request per step with `gh pr create`, using `.github/pull_request_template.md` and the step paths under "Allowed paths". Write `Refs #<issue>`. Write `Closes #<issue>` on the last step only. A step branched from an earlier step uses that branch as `--base`, so the diff and `pr-gates` show this step only. When the earlier pull request merges, set the base to `main` with `gh pr edit <n> --base main`, if GitHub did not do it.
5. After the last step, run `qa`. Put its questions in the end report and in `docs/qa/`.
6. A Reviewer reviews each pull request, except a docs-only pull request (`AGENTS.md`, section "Autonomy"). Post findings as a pull request comment that ends with the marker line of `REVIEW.md`. Fix each finding of medium or higher. Run a new Reviewer on the new head, on the diff since the last reviewed head. A finding is closed only when that Reviewer says so. Each run is one round. A pull request on money, concurrency, schema, or personal data also runs skill `rule-review` and posts its comment.
7. Wait for checks in the background: `gh pr checks <n> --watch --fail-fast`. The pull request is ready when all checks pass and the latest marker for the current head shows no finding of medium or higher. A finding tagged pre-existing does not count. The check `pr-gates` fails a pull request that changes a path outside its allowed list, or lists an AC with no test.
8. Fill the section "Chạy thử local" of the pull request body (`references/pr-local-run.md`). A stacked pull request starts that section with "Merge sau #<n của bước trước>". Then merge the ready pull request with `node scripts/merge.mjs <n>`, in merge order (`HUMAN_DECISIONS.md`, row 50). A stacked pull request merges only after its base pull request is merged and its base is `main`. Never use `gh pr merge`: `.claude/settings.json` denies it in Claude Code. Antigravity has no deny list, so there the rule holds only while agents follow it. Put the pull request in the end report. Go on with the next step.
9. The script refuses a base other than `main`, a red check, and a head with no clean review marker. Then `.github/workflows/deploy.yml` deploys. In the next run, check that the deploy run passed and `/api/health` answers on the service URL. The owner runs `verify-flow` on the live service (`HUMAN_DECISIONS.md`): write the command in `PROGRESS.md` as a step for the owner, and go on. In a later run, read its `report.md` and fix a failure in a new pull request.
10. At the start of each run, update each open pull request of the agents:
    - When its base branch was merged, set the base to `main` with `gh pr edit <n> --base main`, if GitHub did not do it.
    - When its branch is behind its base, or it conflicts, merge the base into the branch with `git merge`. Never rebase and force push. Run `pnpm map` when `@map.md` conflicts.
    - Push, wait for the checks, then run a Reviewer round. Give the Reviewer `git show --remerge-diff <merge sha>` for the merge commit, which shows only what the merge resolved, plus the diff of any other commit since the last reviewed head. The head changed, so `merge.mjs` needs a new marker.
    - Every pull request rewrites `PROGRESS.md`, so two open pull requests often conflict there. Keep the branch text, drop each item that `main` closed, then add each open item from `main` that the branch text lacks.

A fix, chore, or docs change with no brief needs no issue. Branch: `fix/<slug>`, `chore/<slug>`, or `docs/<slug>`. It still gets a pull request and changes only the files its description lists.

After a merge, if `@map.md` on `main` is stale, open `chore/map-refresh` with `pnpm map`.

## Autonomy details

- `AGENTS.md`, section "Autonomy", holds the rules of an unattended run: the task list, the 2-round rule, and the end report.
- You may create test data on the live service. Give each test account the name prefix `test-`.

## Maintain

- `pnpm maintain --once` reads CI and live signals (`scripts/maintain-bands.json`, repo root) and opens or updates issues labelled `maintain`.
- Before the owner triages a live signal (`live_5xx`, `live_health`), the `sre` subagent may diagnose it: symptom, severity, cause, and the command it proposes. It changes nothing on the cloud.
- Triage: the owner decides whether to fix now, schedule, or close with the label `maintain-dismissed` (review that metric's band on the next maintain edit).
- Fix an accepted `maintain` issue on `fix/<slug>` through the normal PR, Reviewer, and `node scripts/merge.mjs <n>` flow. Never add `.skip`, `.only`, or `.todo`.
- Add at least one regression test whose name includes the issue number, for example `#402: ...`.

## Other

- Antigravity maps the roles in `.agents/rules/model-routing.md` and runs CLI tasks through `node scripts/agy-run.mjs`.
- A step may always commit `@map.md`.
- When the next step changes, rewrite `PROGRESS.md` in the same pull request. When a decision needs the user, update `HUMAN_DECISIONS.md` the same way.
