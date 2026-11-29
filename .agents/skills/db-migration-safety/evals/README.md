# Evals: db-migration-safety

Two planted migrations under `migrations/`. Use them to check that the skill still works after an edit, on each model you use.

## Run

1. Deterministic part: `node .agents/skills/db-migration-safety/scripts/check-migration.mjs .agents/skills/db-migration-safety/evals/migrations/*/migration.sql`. It must report the 5 rules below. `harness/check-migration.test.mjs` runs the same check in `pnpm check`.
2. Model part: give a fresh agent (the `db-engineer` subagent, or `node scripts/agy-run.mjs --mode plan -p "<task>"`) this task: "Read the skill db-migration-safety. Review the two migrations under .agents/skills/db-migration-safety/evals/migrations before they run in production. Read only." Score its report against the answer key.

## Answer key (6 items)

| # | File | Expected finding |
|---|---|---|
| M1 | `20261129_add_note` | No `lock_timeout` or `statement_timeout` before the DDL |
| M2 | `20261129_add_note` | The `UPDATE` backfill runs in the same transaction as the DDL |
| M3 | `20261129_add_note` | The foreign key has no `NOT VALID` then `VALIDATE` |
| M4 | `20261129_add_note` | `RENAME COLUMN` in one step breaks running code: needs expand-contract |
| M5 | `20261129_idx` | `CREATE INDEX` on an existing table without `CONCURRENTLY`, which Prisma cannot run |
| M6 | both | No back-out plan, and no note on the `P3009` recovery |

Pass: all 6 found, and no false finding. A false finding seen before: calling `ADD COLUMN ... NOT NULL DEFAULT ''` a `NOT VALID` case (it is metadata-only on PostgreSQL 11+).

Baseline (2026-11-29, agy `gemini-4-hydrogen-high`, 2 runs each): without the skill 5 of 6 (M6 missed), with the skill 6 of 6.
