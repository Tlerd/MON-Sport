// Proves .agents/skills/db-migration-safety/scripts/check-migration.mjs: the deterministic rules of the skill
// db-migration-safety run on each new Prisma migration, so a reviewer does not have to spot them by eye.

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from 'vitest';
import { FIRST_CHECKED, migrationFailures, statements } from '../.agents/skills/db-migration-safety/scripts/check-migration.mjs';

const rules = (sql) => migrationFailures('m.sql', sql).map((f) => f.rule);
const LOCK = "SET LOCAL lock_timeout = '1s';\n";

test('DDL with no lock_timeout fails, also on a schema-qualified or modified name', () => {
  expect(rules('ALTER TABLE "Booking" ADD COLUMN "note" TEXT;')).toEqual(['lock-timeout']);
  expect(rules('ALTER TABLE "public"."Booking" ADD COLUMN "x" TEXT;')).toEqual(['lock-timeout']);
  expect(rules('ALTER TABLE IF EXISTS ONLY public."Booking" ADD COLUMN "x" TEXT;')).toEqual(['lock-timeout']);
  expect(rules('DROP INDEX "B_x_idx";')).toEqual(['lock-timeout']);
});

test('a file that only creates new tables needs no lock_timeout', () => {
  const sql = 'CREATE TABLE "public"."A" ("id" UUID NOT NULL);\nCREATE INDEX "A_id_idx" ON "A"("id");\nALTER TABLE "A" ADD CONSTRAINT "A_pkey" PRIMARY KEY ("id");';
  expect(rules(sql)).toEqual([]);
});

test('a foreign key from a new table to an existing table, or a trigger on one, needs lock_timeout', () => {
  expect(rules('CREATE TABLE "A" ("u" UUID);\nALTER TABLE "A" ADD CONSTRAINT "A_u_fkey" FOREIGN KEY ("u") REFERENCES "User"("id");')).toEqual(['lock-timeout']);
  expect(rules('CREATE TRIGGER "t" AFTER INSERT ON "Match" FOR EACH ROW EXECUTE FUNCTION f();')).toEqual(['lock-timeout']);
});

test('BEGIN, COMMIT, ROLLBACK, or START TRANSACTION inside a Prisma migration fails', () => {
  expect(rules(`BEGIN;\n${LOCK}ALTER TABLE "B" ADD COLUMN "x" TEXT;\nCOMMIT;`)).toEqual(['transaction', 'transaction']);
  expect(rules('START TRANSACTION;\nROLLBACK;')).toEqual(['transaction', 'transaction']);
});

test('RENAME COLUMN, DROP COLUMN, and a table rename fail: they need expand-contract', () => {
  expect(rules(`${LOCK}ALTER TABLE "P" RENAME COLUMN "phone" TO "phoneNumber";`)).toEqual(['expand-contract']);
  expect(rules(`${LOCK}ALTER TABLE "P" DROP COLUMN "phone";`)).toEqual(['expand-contract']);
  expect(rules(`${LOCK}ALTER TABLE "P" RENAME TO "Player";`)).toEqual(['expand-contract']);
});

test('a foreign key or check on an existing table without NOT VALID fails, per action', () => {
  const fk = `${LOCK}ALTER TABLE "B" ADD CONSTRAINT "B_c_fkey" FOREIGN KEY ("c") REFERENCES "C"("id");`;
  expect(rules(fk)).toEqual(['not-valid']);
  expect(rules(fk.replace(/;$/, ' NOT VALID;'))).toEqual([]);
  expect(rules(`${LOCK}ALTER TABLE "B" ADD CHECK ("a" > 0);`)).toEqual(['not-valid']);
  expect(rules(`${LOCK}ALTER TABLE "B" ADD FOREIGN KEY ("c") REFERENCES "C"("id");`)).toEqual(['not-valid']);
  expect(rules(`${LOCK}ALTER TABLE "B" ADD CONSTRAINT "c1" CHECK ("a" > 0), ADD CONSTRAINT "c2" CHECK ("b" > 0) NOT VALID;`)).toEqual(['not-valid']);
  expect(rules(`${LOCK}ALTER TABLE "B" ADD CONSTRAINT "check" UNIQUE ("a");`)).toEqual([]);
});

test('an index on an existing table fails, because Prisma cannot run CONCURRENTLY', () => {
  expect(rules(`${LOCK}CREATE INDEX "B_x_idx" ON "B"("x");`)).toEqual(['index-existing-table']);
  expect(rules(`${LOCK}CREATE UNIQUE INDEX "B_x_key" ON "public"."B"("x");`)).toEqual(['index-existing-table']);
});

test('a backfill in the same file as DDL fails, before or after the DDL', () => {
  expect(rules(`${LOCK}ALTER TABLE "B" ADD COLUMN "x" TEXT;\nUPDATE "B" SET "x" = 'a';`)).toEqual(['backfill']);
  expect(rules(`${LOCK}UPDATE "B" SET "y" = 1;\nALTER TABLE "B" ADD COLUMN "x" TEXT;`)).toEqual(['backfill']);
  expect(rules(`${LOCK}DELETE FROM "B";\nALTER TABLE "B" ADD COLUMN "x" TEXT;`)).toEqual(['backfill']);
  expect(rules(`${LOCK}INSERT INTO "B" ("x") SELECT "x" FROM "C";\nALTER TABLE "B" ADD COLUMN "z" TEXT;`)).toEqual(['backfill']);
  expect(rules(`UPDATE "B" SET "x" = 'a';`)).toEqual([]);
});

test('comments, string literals, and dollar-quoted bodies do not split or count as statements', () => {
  const sql = [
    '-- ALTER TABLE "X" DROP COLUMN "y";',
    '/* DROP TABLE "X"; */',
    'CREATE FUNCTION f() RETURNS trigger AS $$ BEGIN UPDATE "X" SET "a" = 1; RETURN NEW; END; $$ LANGUAGE plpgsql;',
    "INSERT INTO \"Note\" (\"t\") VALUES ('a; DROP TABLE x');",
  ].join('\n');
  expect(statements(sql)).toHaveLength(2);
  expect(rules(sql)).toEqual([]);
});

test('a multi-line statement counts as one', () => {
  expect(rules(`${LOCK}ALTER TABLE "P"\n  RENAME COLUMN "phone"\n  TO "phoneNumber";`)).toEqual(['expand-contract']);
});

test('an allow line skips one rule and must give a reason', () => {
  const sql = `-- migration-check: allow expand-contract contract step of F-040, old column unused since #330\n${LOCK}ALTER TABLE "P" DROP COLUMN "phone";`;
  expect(rules(sql)).toEqual([]);
  expect(rules(`-- migration-check: allow expand-contract\n${LOCK}ALTER TABLE "P" DROP COLUMN "phone";`)).toEqual(['expand-contract']);
});

test('the eval fixture of the skill trips every planted rule', () => {
  const dir = '.agents/skills/db-migration-safety/evals/migrations';
  const found = readdirSync(dir).flatMap((m) => migrationFailures(m, readFileSync(join(dir, m, 'migration.sql'), 'utf8')).map((f) => f.rule));
  expect(new Set(found)).toEqual(new Set(['lock-timeout', 'backfill', 'not-valid', 'expand-contract', 'index-existing-table']));
});

test('every migration from FIRST_CHECKED on passes', () => {
  const dir = 'apps/api/prisma/migrations';
  const checked = readdirSync(dir).filter((m) => m >= FIRST_CHECKED && !m.endsWith('.toml'));
  const failures = checked.flatMap((m) => migrationFailures(m, readFileSync(join(dir, m, 'migration.sql'), 'utf8')));
  expect(failures.map((f) => f.message)).toEqual([]);
});

test('every SQLx migration in apps/api-rs/migrations from FIRST_CHECKED on passes', () => {
  const dir = 'apps/api-rs/migrations';
  const checked = readdirSync(dir).filter((m) => m.endsWith('.sql') && m >= FIRST_CHECKED);
  expect(checked.length).toBeGreaterThan(0);
  const failures = checked.flatMap((m) => migrationFailures(m, readFileSync(join(dir, m), 'utf8')));
  expect(failures.map((f) => f.message)).toEqual([]);
});

test('DROP TABLE needs expand-contract, and DROP TRIGGER on an existing table needs lock_timeout', () => {
  expect(rules(`${LOCK}DROP TABLE "User";`)).toEqual(['expand-contract']);
  expect(rules('DROP TRIGGER "t" ON "Match";')).toEqual(['lock-timeout']);
});

test('a dollar tag with digits keeps the body whole', () => {
  const sql = [
    'CREATE FUNCTION f() RETURNS trigger AS $fn1$',
    'DECLARE x INT;',
    'BEGIN',
    '  UPDATE "X" SET a = 1;',
    '  RETURN NEW;',
    'END;',
    '$fn1$ LANGUAGE plpgsql;',
  ].join('\n');
  expect(rules(sql)).toEqual([]);
});

test('unquoted names fold to lower case, as PostgreSQL does', () => {
  expect(rules('CREATE TABLE booking_log (id uuid);\nCREATE INDEX booking_log_idx ON BOOKING_LOG(id);')).toEqual([]);
  expect(rules('CREATE TABLE "Booking" (id uuid);\nCREATE INDEX b_idx ON booking(id);')).toEqual(['lock-timeout', 'index-existing-table']);
});
