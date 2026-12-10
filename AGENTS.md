# MONSPORT

Web app to book sports courts and join matches. Venue owners confirm by hand; V1 takes no payment. One developer builds with coding agents. Map for every agent.

## Commands

- `pnpm install`: installs the tools and turns on the git hook.
- `pnpm check`: runs tests, type-check, import rules, secret scan (gitleaks, `.gitleaks.toml`), and Cargo (`fmt`, `clippy`, `test`). One line on pass, failing lines on fail.
- `pnpm dev:api` and `pnpm dev:web`: start the API on port 3000 and the web app, which sends `/api` to the API.
- `pnpm db:start`: starts the local Postgres on port 55432. Copy `apps/api/.env.example` to `apps/api/.env`. The API tests need it.
- `pnpm db:sql "<sql>" | --file <path> [--db <name>]`: runs psql on local Postgres (`DATABASE_URL` in `apps/api/.env`); refuses non-local hosts, non-55432 ports, and URL options. Fast local read/seed (e.g. `--db monsport_preview`). Never Cloud SQL.
- `pnpm map`: rewrites `@map.md`, the list of code files with their exported names. Read it to find a file. `pnpm check` fails when it is stale.
- `pnpm docs:vi`: translates each changed file of `docs/en/` into `docs/vi/` (Hydrogen, then Haiku).
- `pnpm maintain`: checks CI and live signals (`--dry-run`, `--once`), logs breaches, and opens or updates `maintain` issues.
- `pnpm graph`: rebuilds code graph in `graphify-out/` (10-20s, no LLM, optional, needs `uv tool install graphifyy`). Writers run it before tracing. Use `graphify explain "<name>"` (callers/imports) and `graphify path "<A>" "<B>"`; skip noisy `graphify query`.

Work is done when `pnpm check` passes. The git hook and CI run the same command. When a command hangs or fails, read `docs/en/van-hanh/**/*known-issues.md`.

## Layout

```
apps/api/src/modules/<name>/           one NestJS module for each domain
apps/api-rs/src/modules/<name>/        one Rust module for each domain (snake_case)
apps/web/src/features/<name>/          one folder for each feature
apps/web/src/app/                      routes and providers; composes the features
apps/web/src/{components,hooks,lib}/   code that every feature can use
packages/shared/src/                   Zod schemas: the one source of the API contract
```

A folder appears when its first feature needs it. `.dependency-cruiser.cjs` holds the import rules, and a violation prints its own fix.

## What to build

Read/edit only `docs/en/`, never `docs/vi/` (owner copy). Port owner edits from `docs/vi/` to `docs/en/`, then run `node scripts/docs-vi.mjs --stamp <path>` (ADR 0010). New docs go to `docs/en/<type>/<YYYY>/<MM>/<YYYY-MM-DD>-<slug>.md` (row 99).

`docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md` is the source of truth. Build a feature from its brief in `docs/en/briefs/`: the brief gives the acceptance criteria, the contract, the build order, and the paths you may edit.

- Start each test name with its criterion label, for example `AC-1: ...`.
- Use the terms of the table "Terms" in the intake. Take table, type, and field names from the data model in `docs/en/requirements/` when it exists.
- Other documents in `docs/en/requirements/` derive from the intake (ADR 0002). Do not invent a rule that conflicts with it.
- Diagrams: skill `ba-diagrams` (Mermaid). An animated flow diagram outside requirements: 200Lab skill `diagram-director`, saved as `docs/en/diagrams/<name>.html` and `<name>.sheet.md`, else a Mermaid `sequenceDiagram`.

## Code

`pnpm check` enforces each rule marked (check), through `harness/{code-rules,rust-rules,source-size}.test.mjs`.

- Write no code comment in a non-test source file under `apps/*/src/` (incl. `.rs`) or `packages/*/src/` (check). Only TS lint/type directives and Rust `#![` / `#[` attributes are allowed.
- Rust (`apps/api-rs/src/lib.rs`): deny `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic`, and `unsafe_code` via crate `#![deny(...)]` (check).
- Use no `any` and no `as unknown as` (check). Narrow an `unknown` value with a type guard or `instanceof`.
- Catch an error only to change the result: a message, a status, a retry, a fallback value, or a cleanup. An empty catch, or a catch that only rethrows, fails the check. Best-effort cleanup (closing a connection, a storage write) may end in `.catch(() => undefined)`.
- API: handle deadlocks/exclusions via `retryOnDeadlock` or `conflictOnDeadlock` in `apps/api/src/modules/database/prisma.service.ts` or helpers in `apps/api-rs/src/modules/database/` (check). Do not duplicate them.
- Web and mobile: call the API through `api()` in `packages/client`. Turn an error into text with `errorMessage` (check). Run a user action through the `useAction` hook of the app.
- Keep each non-test source file (`apps/*/src/`, `packages/*/src/`, incl. `.rs`) at 300 lines or fewer (check). Split by hook, part, or service.
- `apps/web/src/app/` holds routes, providers, and thin wrappers. A page that loads data lives in a feature folder.

## Autonomy

The user starts work with "tiếp tục", "continue", or a goal. Take it to a ready-to-merge PR: plan, build, review, checks green; decide instead of stopping on questions. Merge ready PRs with `node scripts/merge.mjs <n>` only, in merge order (`HUMAN_DECISIONS.md` row 50). It blocks red checks/missing markers, applies `.github/approval-policy.json` from base (row 78), and deploys; never pass `--human` (owner only). Fix deploy failures in a new PR.

- Start with `git status` and `PROGRESS.md`. Read `HUMAN_DECISIONS.md` only when the step touches one of its rows. Finish work in progress first. Without a goal, do the steps in `PROGRESS.md` in order, then the next slice by the launch order in the intake.
- Keep a task list and mark items done. Stop only when the next item needs the user or a rule blocks you (never end with a summary, offer to continue, or non-blocking decisions). Put user-only steps in `PROGRESS.md` and go on.
- End each run with a short report: what is done, the pull requests merged, each one still open with the reason, the assumptions, the service URL, what is next.
- When the intake or a brief leaves a decision open, choose what the intake supports best, or else the safer option. Write it under "Assumptions" with the reason. Record a decision that is costly to reverse in `docs/en/adr/`.
- A finding of medium or higher still open after 2 review rounds, or autofix giving up: choose the safest fix, record the finding in the pull request and `PROGRESS.md`, post `<!-- review-accepted head=<sha> -->` on the pull request, and continue.
- One branch and PR per brief step (`agent-workflow`). A PR that matches a rule of `.github/approval-policy.json` (money, concurrency, schema, personal data, auth, harness) gets the agy Reviewer (Neon) once per head, and `rule-review` on the matching rules for the first four. Any other PR: the session model reads the diff and posts the marker. Load `.agents/skills/agent-workflow/SKILL.md`.
- A pull request that changes only `docs/**/*.md`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, or `README.md` skips the agy Reviewer: the session model reads the diff and posts the marker (`HUMAN_DECISIONS.md`, row 74).
- Before a pull request that changes a screen, run the skill `verify-flow` locally. After a deploy, check the deploy run and `/api/health`; the owner runs `verify-flow` on live.
- Spend time and tokens on the result: read the files a step needs, and run long commands in the background.

## Agent roles

The session model is the Planner, and it gives the last review of each pull request before the merge. agy on `gemini-4-neon-high` is the Reviewer, and agy codes, Hydrogen first. The skill `agent-workflow` holds the coder order, the review rounds, and the fallbacks. The Planner makes a small change itself (docs, config, a fix in a few files). It does not wait for a Coder.

| Role | Does | Never |
|---|---|---|
| Planner | Reads the brief and the code. Writes a plan that lists each file to change | Edits a large change: it sends that to a Coder |
| Reader | Finds and reads files. Use `Explore` for a search over several files | Edits a file, or changes state |
| Coder | Writes the tests first, then the code the plan lists. Runs `pnpm check` | Edits a path the brief does not list |
| Reviewer | Fresh agy on `gemini-4-neon-high` (`node scripts/agy-run.mjs --strong-only --mode plan`); reads `REVIEW.md`; rates high/medium/low | Edits, commits, pushes |
| Last review | The session model. Reads the Reviewer output and the diff, decides each finding, posts the review with its marker, then merges | Writes a large change |

## Never

These keep the work safe. Do not bend them to make work pass:

- Force push, push to `main`, and a merge by any way other than `node scripts/merge.mjs` (no `gh pr merge`, no `--admin`), and `node scripts/merge.mjs` with `--human`.
- Deleting data, a branch, or a cloud resource that this work did not create.
- Writing a secret or a password into code, a log, a commit, or a comment.
- Weakening `pnpm check`, CI, the hooks, or these rules.

## State

Git and the tests hold the state: read `git log --oneline -15` and run `pnpm check`. A criterion with a passing `AC-n` test is done.

`PROGRESS.md` holds the next step. Rewrite it in place when the next step changes, in the same pull request, before the merge. When a feature is done, move its record to `COMPLETED.md`.

`HUMAN_DECISIONS.md` holds each decision or step that only the user can do, with the default that agents follow, and each answered decision that still holds. Its own rules say how to add, answer, and archive a row. Never delete a row.

`docs/` is the record the owner checks the work against. A pull request that changes behavior, a rule, the workflow, the deploy, or a plan updates each document in `docs/en/` that describes it. Delete a document that a newer one replaces, and fix its links.
