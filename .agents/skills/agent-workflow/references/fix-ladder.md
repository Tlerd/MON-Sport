# Fix ladder

Part of the skill `agent-workflow`. Paths such as `scripts/agy-run.mjs` are from the repo root.

Use it when `pnpm check` fails after the coder says the step is done, or when a Reviewer round leaves a finding of medium or higher. The Planner and the last review stay on the session model. The Reviewer stays on agy Neon.

## Goal

Get `pnpm check` green on the same branch without weakening a test or a check.

## Attempts

- An attempt is one fix and one run of `pnpm check`. Send the coder the plan, the failing lines, the diff, and one line on each earlier attempt.
- Make up to 2 attempts with the model that coded the step. In Claude Code sessions, then climb to a stronger model: 2 attempts in total on the Sonnet subagent (`backend` or `frontend`) and `model: opus`, then 1 on `model: fable` only when the failure is hard. Antigravity follows `.agents/rules/model-routing.md`.
- A hard failure is a deadlock (`40P01`), a race, a flaky test with no known cause, or a failure across several modules. Climb after one attempt.
- A step on money, concurrency, the schema, or personal data starts on a strong model (opus).
- A failure only in a test known to be flaky (`PROGRESS.md`) gets one rerun first.
- When a model is out of quota (agy exit 4, or the Claude line of `HUMAN_DECISIONS.md` row 75), go to the next model that has quota. Use `model: haiku` only when no other model has quota, never for a step on money, concurrency, the schema, or personal data.
- A coder that finds the plan wrong (a test that conflicts with the brief) stops. The Planner rewrites the plan.

## Stop

- When the last attempt still fails, leave the pull request open and unmerged. Record the failure in the pull request and `PROGRESS.md`, and go on with other work.
- Never skip or weaken a test. Never post `review-accepted` for a red check.

## Reviewer findings

A finding of medium or higher uses the same attempts. One attempt is one fix, `pnpm check`, and a new Reviewer round on the new head. The 2-round rule in `AGENTS.md`, section "Autonomy", still caps it.
