// Proves .agents/skills/db-migration-safety/scripts/check-migration.mjs: the deterministic rules of the skill
// db-migration-safety run on each new Prisma migration, so a reviewer does not have to spot them by eye.

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from 'vitest';
import { FIRST_CHECKED, migrationFailures } from '../.agents/skills/db-migration-safety/scripts/check-migration.mjs';

const rules = (sql) => migrationFailures('m.sql', sql).map((f) => f.rule);
const LOCK = "SET LOCAL lock_timeout = '1s';\n";

test('DDL with no lock_timeout fails', () => {
  expect(rules('ALTER TABLE "Booking" ADD COLUMN "note" TEXT;')).toEqual(['lock-timeout']);
});

test('a file that only creates new tables needs no lock_timeout', () => {
  const sql = 'CREATE TABLE "A" ("id" UUID NOT NULL);\nCREATE INDEX "A_id_idx" ON "A"("id");\nALTER TABLE "A" ADD CONSTRAINT "A_pkey" PRIMARY KEY ("id");';
  expect(rules(sql)).toEqual([]);
});

test('BEGIN or COMMIT inside a Prisma migration fails', () => {
  expect(rules(`BEGIN;\n${LOCK}ALTER TABLE "B" ADD COLUMN "x" TEXT;\nCOMMIT;`)).toEqual(['transaction', 'transaction']);
});

test('RENAME COLUMN and DROP COLUMN fail: they need expand-contract', () => {
  expect(rules(`${LOCK}ALTER TABLE "P" RENAME COLUMN "phone" TO "phoneNumber";`)).toEqual(['expand-contract']);
  expect(rules(`${LOCK}ALTER TABLE "P" DROP COLUMN "phone";`)).toEqual(['expand-contract']);
});

test('a foreign key or check on an existing table without NOT VALID fails', () => {
  const fk = `${LOCK}ALTER TABLE "B" ADD CONSTRAINT "B_c_fkey" FOREIGN KEY ("c") REFERENCES "C"("id");`;
  expect(rules(fk)).toEqual(['not-valid']);
  expect(rules(`${fk.replace(/;$/, ' NOT VALID;')}`)).toEqual([]);
});

test('an index on an existing table fails, because Prisma cannot run CONCURRENTLY', () => {
  expect(rules(`${LOCK}CREATE INDEX "B_x_idx" ON "B"("x");`)).toEqual(['index-existing-table']);
});

test('a backfill in the same file as DDL fails', () => {
  expect(rules(`${LOCK}ALTER TABLE "B" ADD COLUMN "x" TEXT;\nUPDATE "B" SET "x" = 'a';`)).toEqual(['backfill']);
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
