---
name: db-migration-safety
description: Lock and rollback rules for a PostgreSQL schema migration (Prisma or raw SQL). Use when you write, review, or deploy a migration that adds, changes, or drops a column, an index, or a constraint, or that backfills data.
---

# DB migration safety (PostgreSQL)

A migration runs against live traffic. Even a metadata-only `ADD COLUMN` takes an `ACCESS EXCLUSIVE` lock. While it waits for that lock, every later query on the table queues behind it. Budget the lock, keep each step small, and keep a way back.

## Rules

1. Start each DDL transaction with `SET LOCAL lock_timeout = '1s';`. Add `SET LOCAL statement_timeout = '5s';` to a transaction that takes an exclusive lock (`ADD COLUMN`, `ADD CONSTRAINT ... NOT VALID`, `SET NOT NULL` after a validated check). `VALIDATE CONSTRAINT` scans the table under `SHARE UPDATE EXCLUSIVE`, which does not block reads or writes: give it a longer `statement_timeout`, or none. On a lock timeout the transaction rolls back: retry later, and do not raise `lock_timeout`.
2. One kind of change per transaction. Never backfill inside a transaction that holds an exclusive lock.
3. Create an index on a table with data as `CREATE INDEX CONCURRENTLY`. It cannot run inside a transaction: put it in a migration of its own (Prisma wraps each migration file in a transaction, so check how your tool runs that file).
4. Add a `CHECK` or a foreign key to a table with data in two steps: `ADD CONSTRAINT ... NOT VALID`, then `VALIDATE CONSTRAINT` in a later transaction. To make an existing column `NOT NULL`, validate a `CHECK (col IS NOT NULL)` first; then `SET NOT NULL` skips the scan (PostgreSQL 12+). A new column with `NOT NULL DEFAULT <constant>` is metadata-only on PostgreSQL 11+ and needs no `NOT VALID` step.
5. Backfill in bounded batches (for example 1,000 rows by id range), one commit per batch.
6. Rename or drop a column with expand-contract, never in one step (see below).
7. Write the back-out plan before you run the migration: the SQL or the steps that undo it, and what data it loses. A dropped column has no `git revert`.
8. Run migrations on a direct connection, not through a transaction pooler (PgBouncer, Supabase port 6543). Prisma 5 and 6 use `directUrl` and `?pgbouncer=true`. Prisma 7 has no `directUrl`: `prisma.config.ts` holds the migrate URL, and the driver adapter holds the runtime URL.

## Expand-contract

1. Expand: add the new column, nullable, no default backfill. Own transaction, lock budget.
2. Set the default in a separate transaction, if one is needed.
3. Deploy code that writes both the old and the new column, and reads both. Wait until no old writer runs.
4. Backfill in batches.
5. Add the constraint `NOT VALID`, then `VALIDATE` it.
6. If the old column is `NOT NULL` with no default, drop `NOT NULL` on it first, in its own lock-budgeted migration. Otherwise inserts fail with `23502` once code stops writing it. Then deploy code that reads and writes only the new column, and remove the old column from the ORM schema and every query.
7. Contract: drop the old column in a later release, only when no older revision serves traffic.

## Template

In a raw SQL session, wrap the change in `BEGIN;` and `COMMIT;`. In a tool that already runs the file in a transaction (Prisma), omit them and keep only the `SET LOCAL` lines at the top.

```sql
BEGIN;
SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';
ALTER TABLE "Booking" ADD COLUMN "note" TEXT;
COMMIT;
```

## Check script

Run `node .agents/skills/db-migration-safety/scripts/check-migration.mjs <migration.sql>...` first. It checks rules 1, 2, 3, 4, and 6, and the use of `BEGIN` or `COMMIT`. `pnpm check` runs it on each migration from `FIRST_CHECKED` on. A line `-- migration-check: allow <rule> <reason>` skips one rule in one file; write the reason. The checklist below still needs a reader: the back-out plan and the code that runs before and after.

## Review checklist

Report each item as PASS, FAIL, or N/A, with the file and line:

- [ ] Each DDL transaction sets `lock_timeout`, and each exclusive-lock transaction sets `statement_timeout`.
- [ ] No backfill in the same transaction as DDL.
- [ ] A new index on a table with data uses `CONCURRENTLY`, in its own migration.
- [ ] `CHECK` or `FOREIGN KEY` on a table with data uses `NOT VALID` then `VALIDATE`. `SET NOT NULL` on an existing column follows a validated `CHECK (col IS NOT NULL)`.
- [ ] A rename or drop follows expand-contract across releases.
- [ ] The pull request states the back-out plan and the data it loses.
- [ ] Code deployed before the migration still works with the old schema, and code after it works with the new one.

## In MONSPORT

- Migrations live in `apps/api/prisma/migrations/`. Prisma runs each `migration.sql` in one transaction, so put `SET LOCAL` at the top of the file, write no `BEGIN;` or `COMMIT;`, and split a change into more migration folders when rule 2 needs it.
- The container runs `prisma migrate deploy` before the API starts (`Dockerfile`). A migration that times out stays as a failed row in `_prisma_migrations`, and every later `migrate deploy` stops with `P3009`, so the new revision cannot start. The owner clears it with `prisma migrate resolve --rolled-back <migration_name>`, then deploys again. Say this in the back-out plan of each migration.
- Prisma 7 with `@prisma/adapter-pg`: `apps/api/prisma.config.ts` holds the migrate URL. Do not add `directUrl` to `schema.prisma`.
- A `CREATE INDEX CONCURRENTLY` cannot run inside that transaction. Until the project decides how to run one, keep a new index on a large table out of the migration and record it in `HUMAN_DECISIONS.md`.
- Check a plan or a lock on the local database only: `pnpm db:sql "<sql>" --db <name>`. Never point it at Cloud SQL.
- A change to a booking write path also follows the lock order and the `EXCLUDE` rule of `REVIEW.md`, and runs through `retryOnDeadlock` or `conflictOnDeadlock`.
- A schema change is a heavy step in `AGENTS.md`: it gets the strongest model, a Carbon pass, and the skill `rule-review`.

Evals: `evals/README.md` holds two planted migrations and their answer key. Run it after you edit this skill.

Adapted from agency-agents (MIT). See `.agents/skills/NOTICE-agency-agents.md`.
