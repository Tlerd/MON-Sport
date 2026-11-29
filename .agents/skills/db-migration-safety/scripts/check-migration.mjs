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
  'expand-contract': 'Rename or drop a column or a table with expand-contract across releases (rule 6).',
  'not-valid': 'Add the constraint NOT VALID, then VALIDATE CONSTRAINT in a later migration (rule 4).',
  'index-existing-table':
    'Prisma cannot run CREATE INDEX CONCURRENTLY. Keep the index out of the migration and record it in HUMAN_DECISIONS.md, or allow it for a small table with a reason.',
  backfill: 'Move the UPDATE, INSERT ... SELECT, or DELETE to its own migration, in batches (rules 2 and 5).',
};

const IDENT = String.raw`(?:"[^"]+"|[A-Za-z_]\w*)(?:\.(?:"[^"]+"|[A-Za-z_]\w*))*`;
const tableName = (raw) => {
  const last = raw.split('.').pop();
  return last.startsWith('"') ? last.slice(1, -1) : last.toLowerCase();
};

function allowed(sql) {
  const rules = new Set();
  for (const m of sql.matchAll(/^--[ \t]*migration-check:[ \t]*allow[ \t]+([a-z-]+)[ \t]+(\S.{9,})$/gim)) rules.add(m[1]);
  return rules;
}

/** The statements of `sql`, without comments, split on `;` outside quotes and dollar-quoted bodies. */
export function statements(sql) {
  const out = [];
  let current = '';
  let i = 0;
  while (i < sql.length) {
    const rest = sql.slice(i);
    const dollar = rest.match(/^\$(?:[A-Za-z_]\w*)?\$/);
    if (rest.startsWith('--')) {
      const end = sql.indexOf('\n', i);
      i = end < 0 ? sql.length : end;
    } else if (rest.startsWith('/*')) {
      const end = sql.indexOf('*/', i + 2);
      i = end < 0 ? sql.length : end + 2;
      current += ' ';
    } else if (dollar) {
      const end = sql.indexOf(dollar[0], i + dollar[0].length);
      const stop = end < 0 ? sql.length : end + dollar[0].length;
      current += ' $body$ ';
      i = stop;
    } else if (sql[i] === "'" || sql[i] === '"') {
      const quote = sql[i];
      let j = i + 1;
      while (j < sql.length && !(sql[j] === quote && sql[j + 1] !== quote)) j += sql[j] === quote ? 2 : 1;
      current += quote === '"' ? sql.slice(i, j + 1) : "''";
      i = j + 1;
    } else if (sql[i] === ';') {
      out.push(current);
      current = '';
      i += 1;
    } else {
      current += sql[i];
      i += 1;
    }
  }
  out.push(current);
  return out.map((s) => s.replace(/\s+/g, ' ').trim()).filter(Boolean);
}

function actions(body) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < body.length; i += 1) {
    if (body[i] === '(') depth += 1;
    if (body[i] === ')') depth -= 1;
    if (body[i] === ',' && depth === 0) {
      parts.push(body.slice(start, i).trim());
      start = i + 1;
    }
  }
  parts.push(body.slice(start).trim());
  return parts;
}

/** One `{ rule, message }` for each rule that `sql` breaks. */
export function migrationFailures(file, sql) {
  const list = statements(sql);
  const createTable = new RegExp(String.raw`^CREATE (?:UNLOGGED )?TABLE (?:IF NOT EXISTS )?(${IDENT})`, 'i');
  const created = new Set(list.flatMap((s) => (s.match(createTable) ? [tableName(s.match(createTable)[1])] : [])));
  const existing = (raw) => !created.has(tableName(raw));
  const alterRe = new RegExp(String.raw`^ALTER TABLE (?:(?:IF EXISTS|ONLY) )*(${IDENT}) (.*)$`, 'i');
  const indexRe = new RegExp(String.raw`^CREATE (?:UNIQUE )?INDEX (?:CONCURRENTLY )?(?:IF NOT EXISTS )?(?:${IDENT} )?ON (?:ONLY )?(${IDENT})`, 'i');
  const triggerRe = new RegExp(String.raw`^CREATE (?:OR REPLACE )?(?:CONSTRAINT )?TRIGGER .* ON (${IDENT})`, 'i');
  const referencesRe = new RegExp(String.raw`\bREFERENCES (${IDENT})`, 'gi');
  const dropTriggerRe = new RegExp(String.raw`^DROP TRIGGER (?:IF EXISTS )?${IDENT} ON (${IDENT})`, 'i');
  const dml = (s) => /^(UPDATE|DELETE)\b|^INSERT INTO .* SELECT\b/i.test(s);

  const touchesExisting = (s) => {
    const alter = s.match(alterRe);
    const index = s.match(indexRe);
    const trigger = s.match(triggerRe);
    const dropTrigger = s.match(dropTriggerRe);
    const refs = [...s.matchAll(referencesRe)].some((m) => existing(m[1]));
    return Boolean((alter && existing(alter[1])) || (index && existing(index[1])) || (trigger && existing(trigger[1])) || refs || (dropTrigger && existing(dropTrigger[1])) || /^DROP (TABLE|INDEX)\b/i.test(s));
  };
  const ddlOnExisting = list.some(touchesExisting);

  const found = [];
  let lock = false;
  let lockReported = false;
  for (const s of list) {
    if (/^SET (LOCAL )?lock_timeout/i.test(s)) lock = true;
    if (/^(BEGIN|COMMIT|ROLLBACK|START TRANSACTION)\b/i.test(s)) found.push('transaction');
    if (touchesExisting(s) && !lock && !lockReported) {
      found.push('lock-timeout');
      lockReported = true;
    }
    const alter = s.match(alterRe);
    if (alter && existing(alter[1])) {
      for (const action of actions(alter[2])) {
        if (/^(RENAME COLUMN|RENAME TO|DROP COLUMN|RENAME \S+ TO)\b/i.test(action)) found.push('expand-contract');
        const constraint = new RegExp(String.raw`^ADD (?:CONSTRAINT ${IDENT} )?(FOREIGN KEY|CHECK)\b`, 'i');
        if (constraint.test(action) && !/\bNOT VALID$/i.test(action)) found.push('not-valid');
      }
    }
    if (/^DROP TABLE\b/i.test(s)) found.push('expand-contract');
    const index = s.match(indexRe);
    if (index && existing(index[1])) found.push('index-existing-table');
    if (dml(s) && ddlOnExisting) found.push('backfill');
  }
  const allow = allowed(sql);
  return found.filter((rule) => !allow.has(rule)).map((rule) => ({ rule, message: `FAIL migration: ${file} breaks "${rule}". ${FIX[rule]}` }));
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const failures = process.argv.slice(2).flatMap((f) => migrationFailures(f, readFileSync(f, 'utf8')));
  for (const f of failures) console.log(f.message);
  if (failures.length === 0) console.log('migration check ok');
  process.exitCode = failures.length ? 1 : 0;
}
