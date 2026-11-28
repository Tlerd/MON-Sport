---
name: db-migration-safety
description: Lock and rollback rules for a PostgreSQL schema migration (Prisma or raw SQL). Use when you write, review, or deploy a migration that adds, changes, or drops a column, an index, or a constraint, or that backfills data.
---

# DB migration safety (PostgreSQL)

A migration runs against live traffic. Even a metadata-only `ADD COLUMN` takes an `ACCESS EXCLUSIVE` lock. While it waits for that lock, every later query on the table queues behind it. Budget the lock, keep each step small, and keep a way back.

## Rules

1. Start each DDL transaction with `SET LOCAL lock_timeout = '1s';` and `SET LOCAL statement_timeout = '5s';`. On timeout the transaction rolls back. Retry later; do not raise the timeout.
2. One kind of change per transaction. Never backfill inside a transaction that holds an exclusive lock.
3. Create an index on a table with data as `CREATE INDEX CONCURRENTLY`. It cannot run inside a transaction: put it in a migration of its own (Prisma wraps each migration file in a transaction, so check how your tool runs that file).
4. Add a `CHECK` or a foreign key to a table with data in two steps: `ADD CONSTRAINT ... NOT VALID`, then `VALIDATE CONSTRAINT` in a later transaction. To make an existing column `NOT NULL`, validate a `CHECK (col IS NOT NULL)` first; then `SET NOT NULL` skips the scan (PostgreSQL 12+). A new column with `NOT NULL DEFAULT <constant>` is metadata-only on PostgreSQL 11+ and needs no `NOT VALID` step.
5. Backfill in bounded batches (for example 1,000 rows by id range), one commit per batch.
6. Rename or drop a column with expand-contract, never in one step (see below).
7. Write the back-out plan before you run the migration: the SQL or the steps that undo it, and what data it loses. A dropped column has no `git revert`.
8. With a transaction pooler (PgBouncer, Supabase port 6543), Prisma needs `?pgbouncer=true` on the URL, and `prisma migrate` needs a direct connection (`directUrl`).

## Expand-contract

1. Expand: add the new column, nullable, no default backfill. Own transaction, lock budget.
2. Set the default in a separate transaction, if one is needed.
3. Deploy code that writes both the old and the new column, and reads both. Wait until no old writer runs.
4. Backfill in batches.
5. Add the constraint `NOT VALID`, then `VALIDATE` it.
6. Deploy code that reads only the new column.
7. Contract: drop the old column in a later release.

## Template

```sql
BEGIN;
SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';
ALTER TABLE "Booking" ADD COLUMN "note" TEXT;
COMMIT;
```

## Review checklist

Report each item as PASS, FAIL, or N/A, with the file and line:

- [ ] Each DDL transaction sets `lock_timeout` and `statement_timeout`.
- [ ] No backfill in the same transaction as DDL.
- [ ] A new index on a table with data uses `CONCURRENTLY`, in its own migration.
- [ ] `NOT NULL`, `CHECK`, or `FOREIGN KEY` on a table with data uses `NOT VALID` then `VALIDATE`.
- [ ] A rename or drop follows expand-contract across releases.
- [ ] The pull request states the back-out plan and the data it loses.
- [ ] Code deployed before the migration still works with the old schema, and code after it works with the new one.

## In MONSPORT

- Migrations live in `apps/api/prisma/migrations/`. Prisma runs each `migration.sql` in one transaction, so put `SET LOCAL` at the top of the file and split a change into more migration folders when rule 2 needs it.
- A `CREATE INDEX CONCURRENTLY` cannot run inside that transaction. Until the project decides how to run one, keep a new index on a large table out of the migration and record it in `HUMAN_DECISIONS.md`.
- Check a plan or a lock on the local database only: `pnpm db:sql "<sql>" --db <name>`. Never point it at Cloud SQL.
- A change to a booking write path also follows the lock order and the `EXCLUDE` rule of `REVIEW.md`, and runs through `retryOnDeadlock` or `conflictOnDeadlock`.
- A schema change is a heavy step in `AGENTS.md`: it gets the strongest model, a Carbon pass, and the skill `rule-review`.

Adapted from agency-agents (MIT). See `.agents/skills/NOTICE-agency-agents.md`.
