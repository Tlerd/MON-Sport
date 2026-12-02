# agy multi-agent modes

Part of the skill `agent-workflow`. Paths such as `scripts/agy-run.mjs` are from the repo root.

agy 1.5.20 and later has five ways to run more than one agent. Pick one by the shape of the task. The default is one coder and one Reviewer, by the sections "Roles" and "Reviewer rounds" of `SKILL.md`. Use a mode below only when its row fits.

| Mode | How it works | Use it for | Do not use it for |
|---|---|---|---|
| Subagent (`invoke_subagent`) | One agent in its own context, in the background | A Reader search, a side check, a test run (`.agents/rules/model-routing.md`) | Work that needs several agents to share results |
| `/boost <task>` | Strategy, then workers that challenge the answer, then an independent check | One hard question: a race, a deadlock, a lock order, a tricky migration | Work that splits into independent parts |
| `/swarm <task>` | A coordinator, workers on a shared board, a `@verifier` | A shared part with edits in 3 or more feature folders, only by `references/swarm.md` | Fewer than 3 folders, or import changes only |
| `/teamwork <goal>` | An interview with the user, milestones, an Auditor at each milestone | Nothing in an unattended run | Any run without the owner present |
| `/run-workflow <task>` | A Python script that runs agents in `parallel` or `pipeline` and returns JSON | The same read-only check over many files | Agents that must talk to each other |

## Rules

- A subagent is a tool call in the session (`invoke_subagent`), not a CLI run. Run `/boost` and `/run-workflow` as `node scripts/agy-run.mjs --mode plan -p "/<mode> <task>"`. Run `/swarm` with the command in `references/swarm.md` only.
- Tell `/boost` and `/run-workflow` to edit no file. They find and report. A coder makes the change.
- `/boost` needs a paid plan. A run can take seconds or hours. Give it `--print-timeout 30m`. For a step on money, concurrency, the schema, or personal data, add `--strong-only`, as for the plan of that step.
- `/boost` output is a finding, not a review. It never replaces the Reviewer round or the `rule-review` skill.
- `/run-workflow`: give the file list and the JSON fields in the task, and ask for model `flash` for a simple count or extraction. A failed item cancels the other items: run again for the missing files.
- `/teamwork` blocks on its interview and stores state in `~/teamwork_projects/`. The brief, step, and pull request flow of `SKILL.md` already does its job. Do not start it.
- Check each result against the code (file:line, a `grep`, or a count) before you act on it or quote it.

## Fit in this project

- Before the plan of a step on money or concurrency, ask `/boost` the risk question. Example: "Can two owners confirm overlapping bookings on one court at the same time?"
- A brief check over many briefs (AC count, missing contract, paths): `/run-workflow`.
- A business rule check over several modules before `rule-review`: `/run-workflow`, one agent for each module.
- A QA pass of the intake against code, one agent for each feature: `/run-workflow`.

## Trial, 2026-12-03

- `agy --mode plan -p "/run-workflow ..."`: 3 `flash` agents counted the AC labels of briefs F-030, F-031, and F-032 in parallel. 36 s. The counts 10, 14, and 9 matched `grep`.
- `agy --mode plan -p "/boost ..."`: the booking confirm race question above. 119 s, with a `DeepInvestigator`. Answer "no", with correct evidence: the `FOR UPDATE` on `Court` in `owner-bookings.service.ts`, and the `Booking_no_overlap` constraint.
- `/swarm`: the trial of 2026-11-12 is in `references/swarm.md`. `/teamwork`: not run, because it needs the interview.
