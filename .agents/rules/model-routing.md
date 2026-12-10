# Model routing for Antigravity

AGENTS.md defines the roles. This file maps them to Antigravity models.

- Start each CLI run through `node scripts/agy-run.mjs <agy args>`. It runs `gemini-4-hydrogen-high`, then `claude-sonnet-5-5-medium` at medium effort, then `claude-opus-5-5-high`, then `claude-sonnet-5-5-high`, each at high effort except Sonnet medium. The Gemini models share one quota, so the list has no second Gemini model.
- Planner, then Coder in an Antigravity session: the session model is Orchestrator (`gemini-pro-orchestrator-neon`). Gemini 4 Neon High plans, explores, and reviews the result. Gemini 4 Hydrogen High edits, builds, and runs the tests. Set the two roles in Settings > Models > Orchestrator Settings, or in `/model` in the CLI. `--effort` does not apply to Orchestrator. The Gemini models share one quota, so when Orchestrator is out of quota, switch the session to `claude-sonnet-5-5-medium`. It writes the plan before it edits a file.
- Orchestrator is one agent that hands off between two models in one turn. It is not a subagent mode. A headless coder run of `agy-run.mjs` gets a plan, so it stays on Hydrogen.
- A step that changes money, concurrency, the schema, or personal data: get the plan from `node scripts/agy-run.mjs --strong-only --mode plan -p "<task>. Plan only: list each file to change and each test to write. Do not edit."` before you code.
- Reader: `invoke_subagent` with TypeName `research` and Model `flash`.
- Tester: `invoke_subagent` with Model `gemini-4-hydrogen-high`. It runs `pnpm check` and verify-flow, and reports. It never writes code. Code always runs on the session model.
- Swarm: `/swarm` runs only on `gemini-4-hydrogen-high`, for every worker and the verifier (the task text sets it; check the run output), and only as `.agents/skills/agent-workflow/references/swarm.md` says.
- `/boost`, `/run-workflow`, and `/teamwork`: only as `.agents/skills/agent-workflow/references/multi-agent-modes.md` says. Never start `/teamwork` in an unattended run.
- Usage: run `node scripts/agy-run.mjs --check-usage` at the start of each task and before each new branch. Past the weekly Claude line, `agy-run.mjs` runs on the Gemini models only (`HUMAN_DECISIONS.md`, row 75).
- Plan mode keeps the planner and the reviewer read only. Never give them `--dangerously-skip-permissions`.
- To wait for CI or a scheduled check, use the `schedule` tool, not a sleep loop.
- Fix ladder: `.agents/skills/agent-workflow/references/fix-ladder.md`. In Antigravity, retry once on the session model, then once on the next model of its list. Still red: hand the step back to Claude Code with the failing lines, or when Claude is out, leave the pull request open and unmerged, record the failing lines in it and in `PROGRESS.md`, and go on with another item.
- When Claude is out of quota, the Antigravity session takes both Claude roles: it plans, and it gives the last review. The Reviewer is still a fresh `--strong-only` session. The session merges with `node scripts/merge.mjs <n>` only after that Reviewer has no open finding of medium or higher.
