#!/usr/bin/env node
// Gate: each AC that the pull request description lists has a test whose name starts with its label.
// A test file that the pull request changes may hold the test. An unfilled template line does not count.
//
// CI: PR_BODY=<description> node scripts/ac-check.mjs --base origin/main

import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';

/** Labels from lines such as "- [x] AC-3: BookingForm.test.tsx" or "AC-3a: ...". A line with nothing after the colon is unfilled. */
export function listedAcs(body = '') {
  const labels = [...body.matchAll(/^[ \t]*(?:-[ \t]*(?:\[[ xX]\][ \t]*)?)?(AC-\d+[a-z]?)[ \t]*:[ \t]*\S/gm)].map((m) => m[1]);
  return [...new Set(labels)];
}

/** Labels at the start of a title: right after "it(" or "test(", or alone on a line for a wrapped title. A skipped test does not count. */
export function testedAcs(text) {
  const found = [...text.matchAll(/(?:\b(?:it|test)\(\s*|^[ \t]*)(['"`])(AC-\d+[a-z]?)(?![\w])/gm)].map((m) => m[2]);
  return new Set(found);
}

const RUST_RAW_STRING = /(?:b|c)?r(#*)"/y;
const RUST_CHAR = /'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^'\\\n\r])'/y;
const RUST_AC_FN = /(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+[aA][cC]_(\d+)([a-zA-Z])?_\w*\s*\(/y;
const RUST_TEST_ATTR = /^(?:(?:tokio|sqlx)\s*::\s*)?test(?:\s*\(|$)/;
const RUST_IGNORE_ATTR = /^ignore(?:\s*=|$)/;

function skipRustString(text, i) {
  const n = text.length;
  i += 1;
  while (i < n) {
    if (text[i] === '\\') {
      i += text[i + 1] === '\r' && text[i + 2] === '\n' ? 3 : 2;
    } else if (text[i] === '"') {
      return i + 1;
    } else {
      i += 1;
    }
  }
  return i;
}

function skipRustRawString(text, i) {
  if (i > 0 && /[A-Za-z0-9_]/.test(text[i - 1])) return -1;
  RUST_RAW_STRING.lastIndex = i;
  const match = RUST_RAW_STRING.exec(text);
  if (!match) return -1;
  const closing = `"${'#'.repeat(match[1].length)}`;
  const end = text.indexOf(closing, RUST_RAW_STRING.lastIndex);
  return end === -1 ? text.length : end + closing.length;
}

function skipRustComment(text, i) {
  const n = text.length;
  if (text[i] === '/' && text[i + 1] === '/') {
    const end = text.indexOf('\n', i + 2);
    return end === -1 ? n : end + 1;
  }
  if (text[i] === '/' && text[i + 1] === '*') {
    i += 2;
    let depth = 1;
    while (i < n && depth > 0) {
      if (text[i] === '/' && text[i + 1] === '*') {
        depth += 1;
        i += 2;
      } else if (text[i] === '*' && text[i + 1] === '/') {
        depth -= 1;
        i += 2;
      } else {
        i += 1;
      }
    }
    return i;
  }
  return -1;
}

function readRustAttr(text, i) {
  const n = text.length;
  const start = i + 2;
  i = start;
  let depth = 1;
  while (i < n && depth > 0) {
    const commentEnd = skipRustComment(text, i);
    if (commentEnd !== -1) {
      i = commentEnd;
      continue;
    }
    const rawEnd = skipRustRawString(text, i);
    if (rawEnd !== -1) {
      i = rawEnd;
      continue;
    }
    if (text[i] === '"') {
      i = skipRustString(text, i);
      continue;
    }
    if (text[i] === '[') {
      depth += 1;
    } else if (text[i] === ']') {
      depth -= 1;
      if (depth === 0) return { inner: text.slice(start, i).trim(), next: i + 1 };
    }
    i += 1;
  }
  return { inner: text.slice(start, i).trim(), next: i };
}

/** Rust test functions named `ac_<n>[a-z]?_...` with `#[test]`, `#[tokio::test]`, or `#[sqlx::test]` and no `#[ignore]`, mapped to `AC-<n>[a-z]`. */
export function testedRustAcs(text) {
  const found = new Set();
  const n = text.length;
  let attrs = [];
  let i = 0;

  while (i < n) {
    const ch = text[i];
    if (ch === ' ' || ch === '\t' || ch === '\r' || ch === '\n') {
      i += 1;
      continue;
    }
    const commentEnd = skipRustComment(text, i);
    if (commentEnd !== -1) {
      i = commentEnd;
      continue;
    }
    if (ch === '#' && text[i + 1] === '[') {
      const { inner, next } = readRustAttr(text, i);
      attrs.push(inner);
      i = next;
      continue;
    }
    if (ch === '#' && text[i + 1] === '!' && text[i + 2] === '[') {
      attrs = [];
      i = readRustAttr(text, i + 1).next;
      continue;
    }
    const rawEnd = skipRustRawString(text, i);
    if (rawEnd !== -1) {
      attrs = [];
      i = rawEnd;
      continue;
    }
    if (ch === '"') {
      attrs = [];
      i = skipRustString(text, i);
      continue;
    }
    if (ch === "'") {
      RUST_CHAR.lastIndex = i;
      const charMatch = RUST_CHAR.exec(text);
      if (charMatch) {
        attrs = [];
        i = RUST_CHAR.lastIndex;
        continue;
      }
    }
    if (/[A-Za-z_]/.test(ch) && (i === 0 || !/[A-Za-z0-9_]/.test(text[i - 1]))) {
      RUST_AC_FN.lastIndex = i;
      const fnMatch = RUST_AC_FN.exec(text);
      if (fnMatch) {
        const isTest = attrs.some((attr) => RUST_TEST_ATTR.test(attr));
        const isIgnored = attrs.some((attr) => RUST_IGNORE_ATTR.test(attr));
        if (isTest && !isIgnored) {
          found.add(`AC-${fnMatch[1]}${(fnMatch[2] ?? '').toLowerCase()}`);
        }
        attrs = [];
        i = RUST_AC_FN.lastIndex;
        continue;
      }
      attrs = [];
      while (i < n && /[A-Za-z0-9_]/.test(text[i])) i += 1;
      continue;
    }
    attrs = [];
    i += 1;
  }

  return found;
}

export const missingAcs = (labels, tested) => labels.filter((label) => !tested.has(label));

if (import.meta.main) {
  const base = process.argv[process.argv.indexOf('--base') + 1] || 'origin/main';
  const labels = listedAcs(process.env.PR_BODY ?? '');
  if (!labels.length) {
    console.log('ac-check ok: the description lists no AC');
    process.exit(0);
  }
  const diff = spawnSync('git', ['diff', '--name-only', '--no-renames', `${base}...HEAD`], { encoding: 'utf8' });
  if (diff.status !== 0) {
    console.error(`FAIL ac-check: git diff ${base}...HEAD failed\n${diff.stderr}`);
    process.exit(1);
  }
  const tested = new Set();
  for (const file of diff.stdout.split(/\r?\n/).filter((f) => existsSync(f))) {
    if (/\.test\.[cm]?[jt]sx?$/.test(file)) {
      for (const label of testedAcs(readFileSync(file, 'utf8'))) tested.add(label);
    } else if (/^apps\/api-rs\/.*\.rs$/.test(file)) {
      for (const label of testedRustAcs(readFileSync(file, 'utf8'))) tested.add(label);
    }
  }
  const missing = missingAcs(labels, tested);
  if (missing.length) {
    console.error(
      `FAIL ac-check: no changed test file has a test named ${missing.join(', ')}\n` +
        'Fix: name the test "AC-n: ...", or remove the AC from the description when this pull request does not cover it.',
    );
    process.exit(1);
  }
  console.log(`ac-check ok: ${labels.join(', ')}`);
}
