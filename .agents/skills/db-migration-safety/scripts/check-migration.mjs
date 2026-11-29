#!/usr/bin/env node
// Deterministic rules of the skill db-migration-safety, run on Prisma migration SQL.
// Usage: node .agents/skills/db-migration-safety/scripts/check-migration.mjs <migration.sql>...
// `pnpm check` runs it, through harness/check-migration.test.mjs, on every migration from FIRST_CHECKED on.
// A line `-- migration-check: allow <rule> <reason>` skips one rule in that file; the reason is required.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/** Migrations older than this folder name were written before the rules and are not checked. */
export const FIRST_CHECKED = '20261130000000';

const FIX = {
  'lock-timeout': "Put `SET LOCAL lock_timeout = '1s';` at the top of the file (rule 1).",
  transaction: 'Remove BEGIN and COMMIT: Prisma already runs the file in one transaction.',
  'expand-contract': 'Rename or drop a column with expand-contract across releases (rule 6).',
  'not-valid': 'Add the constraint NOT VALID, then VALIDATE CONSTRAINT in a later migration (rule 4).',
  'index-existing-table':
    'Prisma cannot run CREATE INDEX CONCURRENTLY. Keep the index out of the migration and record it in HUMAN_DECISIONS.md, or allow it for a small table with a reason.',
  backfill: 'Move the UPDATE, INSERT ... SELECT, or DELETE to its own migration, in batches (rules 2 and 5).',
};

const name = (raw) => raw.replace(/"/g, '').split('.').pop();

function allowed(sql) {
  const rules = new Set();
  for (const m of sql.matchAll(/^--[ \t]*migration-check:[ \t]*allow[ \t]+([a-z-]+)[ \t]+(\S.{9,})$/gim)) rules.add(m[1]);
  return rules;
}

function statements(sql) {
  return sql
    .replace(/--[^\n]*/g, '')
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .split(';')
    .map((s) => s.replace(/\s+/g, ' ').trim())
    .filter(Boolean);
}

/** One `{ rule, message }` for each rule that `sql` breaks. */
export function migrationFailures(file, sql) {
  const list = statements(sql);
  const created = new Set(
    list.flatMap((s) => {
      const m = s.match(/^CREATE TABLE (?:IF NOT EXISTS )?("?[\w.]+"?)/i);
      return m ? [name(m[1])] : [];
    }),
  );
  const existing = (raw) => !created.has(name(raw));
  const found = [];
  let lock = false;
  let ddlOnExisting = false;
  for (const s of list) {
    if (/^SET (LOCAL )?lock_timeout/i.test(s)) lock = true;
    if (/^(BEGIN|COMMIT|ROLLBACK|START TRANSACTION)\b/i.test(s)) found.push('transaction');
    const alter = s.match(/^ALTER TABLE (?:ONLY )?(?:IF EXISTS )?("?[\w.]+"?) (.*)$/i);
    const index = s.match(/^CREATE (?:UNIQUE )?INDEX (?:CONCURRENTLY )?(?:IF NOT EXISTS )?\S* ?ON (?:ONLY )?("?[\w.]+"?)/i);
    const drop = /^DROP (TABLE|INDEX)\b/i.test(s);
    const onExisting = (alter && existing(alter[1])) || (index && existing(index[1])) || drop;
    if (onExisting && !lock) found.push('lock-timeout');
    if (onExisting) ddlOnExisting = true;
    if (alter && existing(alter[1])) {
      if (/\b(RENAME COLUMN|DROP COLUMN|RENAME TO)\b/i.test(alter[2])) found.push('expand-contract');
      if (/\bADD CONSTRAINT\b.*\b(FOREIGN KEY|CHECK)\b/i.test(alter[2]) && !/\bNOT VALID\b/i.test(alter[2])) found.push('not-valid');
    }
    if (index && existing(index[1])) found.push('index-existing-table');
    if (/^(UPDATE|DELETE)\b|^INSERT INTO .* SELECT\b/i.test(s) && ddlOnExisting) found.push('backfill');
  }
  const allow = allowed(sql);
  const seenLock = found.indexOf('lock-timeout');
  return found
    .filter((rule, i) => !allow.has(rule) && (rule !== 'lock-timeout' || i === seenLock))
    .map((rule) => ({ rule, message: `FAIL migration: ${file} breaks "${rule}". ${FIX[rule]}` }));
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const failures = process.argv.slice(2).flatMap((f) => migrationFailures(f, readFileSync(f, 'utf8')));
  for (const f of failures) console.log(f.message);
  if (failures.length === 0) console.log('migration check ok');
  process.exitCode = failures.length ? 1 : 0;
}
