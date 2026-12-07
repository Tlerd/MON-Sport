import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from 'vitest';

const ROOT = join(import.meta.dirname, '..');
const FIXTURES = join(import.meta.dirname, 'fixtures', 'rust');
const RUST_SOURCE = /^apps\/api-rs\/src\/.+\.rs$/;
const RUST_TEST = /(?:^|\/)tests\/|_test\.rs$/;
const DATABASE_PREFIX = 'apps/api-rs/src/modules/database/';

function isCheckedRustSource(path) {
  return RUST_SOURCE.test(path) && !RUST_TEST.test(path);
}

function isDatabaseModule(path) {
  return path.startsWith(DATABASE_PREFIX);
}

function findRustCommentLines(text) {
  const lines = new Set();
  let line = 1;
  let i = 0;
  const n = text.length;

  while (i < n) {
    const ch = text[i];
    if (ch === '\n') {
      line += 1;
      i += 1;
      continue;
    }
    if (ch === '/' && text[i + 1] === '/') {
      lines.add(line);
      i += 2;
      while (i < n && text[i] !== '\n') i += 1;
      continue;
    }
    if (ch === '/' && text[i + 1] === '*') {
      lines.add(line);
      i += 2;
      let depth = 1;
      while (i < n && depth > 0) {
        if (text[i] === '\n') {
          line += 1;
          i += 1;
        } else if (text[i] === '/' && text[i + 1] === '*') {
          depth += 1;
          i += 2;
        } else if (text[i] === '*' && text[i + 1] === '/') {
          depth -= 1;
          i += 2;
        } else {
          i += 1;
        }
      }
      continue;
    }
    if (i === 0 || !/[A-Za-z0-9_]/.test(text[i - 1])) {
      const rawMatch = text.slice(i).match(/^(?:b|c)?r(#*)"/);
      if (rawMatch) {
        const hashes = rawMatch[1].length;
        i += rawMatch[0].length;
        const closing = `"${'#'.repeat(hashes)}`;
        while (i < n) {
          if (text.startsWith(closing, i)) {
            i += closing.length;
            break;
          }
          if (text[i] === '\n') line += 1;
          i += 1;
        }
        continue;
      }
    }
    if (ch === '"') {
      i += 1;
      while (i < n) {
        if (text[i] === '\\') {
          if (text[i + 1] === '\r' && text[i + 2] === '\n') {
            line += 1;
            i += 3;
          } else if (text[i + 1] === '\n') {
            line += 1;
            i += 2;
          } else {
            i += 2;
          }
        } else if (text[i] === '"') {
          i += 1;
          break;
        } else {
          if (text[i] === '\n') line += 1;
          i += 1;
        }
      }
      continue;
    }
    if (ch === "'") {
      const charMatch = text.slice(i).match(/^'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^'\\\n\r])'/);
      if (charMatch) {
        i += charMatch[0].length;
        continue;
      }
    }
    i += 1;
  }

  return [...lines].sort((a, b) => a - b);
}

function findSqlStateLines(text) {
  const lines = new Set();
  for (const match of text.matchAll(/"(?:40P01|23P01)"/gi)) {
    lines.add(text.slice(0, match.index).split(/\r?\n/).length);
  }
  return [...lines].sort((a, b) => a - b);
}

function loadRustFiles() {
  return execFileSync('git', ['ls-files', '-z', '--cached', '--others', '--exclude-standard'], {
    cwd: ROOT,
    encoding: 'utf8',
  })
    .split('\0')
    .filter(isCheckedRustSource)
    .flatMap((path) => {
      try {
        return [{ path, text: readFileSync(join(ROOT, path), 'utf8') }];
      } catch (err) {
        if (err.code === 'ENOENT') return [];
        throw err;
      }
    });
}

test('Rust source selection includes non-test src files and skips tests and build scripts', () => {
  expect(isCheckedRustSource('apps/api-rs/src/main.rs')).toBe(true);
  expect(isCheckedRustSource('apps/api-rs/src/modules/bookings/service.rs')).toBe(true);
  expect(isCheckedRustSource('apps/api-rs/src/modules/bookings/service_test.rs')).toBe(false);
  expect(isCheckedRustSource('apps/api-rs/src/modules/bookings/tests/mod.rs')).toBe(false);
  expect(isCheckedRustSource('apps/api-rs/tests/health.rs')).toBe(false);
  expect(isCheckedRustSource('apps/api-rs/build.rs')).toBe(false);
});

test('Rust fixtures validate comment and SQLSTATE rules', () => {
  const good = readFileSync(join(FIXTURES, 'good.rs'), 'utf8');
  expect(findRustCommentLines(good)).toEqual([]);
  expect(findSqlStateLines(good)).toEqual([]);

  const badComments = readFileSync(join(FIXTURES, 'bad_comments.rs'), 'utf8');
  expect(findRustCommentLines(badComments)).toEqual([1, 3, 4, 10]);

  const badSqlstate = readFileSync(join(FIXTURES, 'bad_sqlstate.rs'), 'utf8');
  expect(findSqlStateLines(badSqlstate)).toEqual([2]);

  const dbAllowed = readFileSync(join(FIXTURES, 'database', 'allowed.rs'), 'utf8');
  expect(findRustCommentLines(dbAllowed)).toEqual([]);
  expect(findSqlStateLines(dbAllowed)).toEqual([2, 6]);
  expect(isDatabaseModule('apps/api-rs/src/modules/database/deadlock.rs')).toBe(true);
  expect(isDatabaseModule('apps/api-rs/src/modules/bookings/service.rs')).toBe(false);
});

test('Rust comment matcher ignores attributes, strings, raw strings, and lifetimes while flagging all comments', () => {
  expect(findRustCommentLines('#[doc = "https://example.com"]\nfn f<\'a>(_s: &\'a str) {}')).toEqual([]);
  expect(findRustCommentLines('// clippy: allow\nfn f() {}')).toEqual([1]);
  expect(findRustCommentLines('#[allow(dead_code)] // note\nfn f() {}')).toEqual([1]);
  expect(findRustCommentLines('/* outer /* inner */ still comment */\nfn f() {}')).toEqual([1]);
  expect(findRustCommentLines('let r = br#"// inside byte raw string"#;')).toEqual([]);
});

test('no non-test Rust source file has comments', () => {
  const violations = loadRustFiles().flatMap((file) =>
    findRustCommentLines(file.text).map(
      (line) => `FAIL rust: ${file.path}:${line} has a comment. Fix: remove the comment; use #![...] or #[...] attributes for directives.`,
    ),
  );
  expect(violations).toEqual([]);
});

test('no non-test Rust source file uses 40P01 or 23P01 outside modules/database', () => {
  const violations = loadRustFiles()
    .filter((file) => !isDatabaseModule(file.path))
    .flatMap((file) =>
      findSqlStateLines(file.text).map(
        (line) =>
          `FAIL rust: ${file.path}:${line} matches raw SQLSTATE 40P01/23P01. Fix: use the helpers in apps/api-rs/src/modules/database/.`,
      ),
    );
  expect(violations).toEqual([]);
});
