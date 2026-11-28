import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { afterEach, describe, expect, test } from 'vitest';
import {
  buildCheckEntry,
  checkLogPath,
  computeStateKey,
  computeTreeHash,
  lastResultFor,
  lastResultForFiles,
  parseVitestFailures,
  readCheckLog,
  recordCheckResult,
  stagedMatchesDisk,
} from '../scripts/check-log.mjs';

// The git hook exports GIT_INDEX_FILE and other GIT_* variables. A temporary repository must not read them.
const cleanEnv = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith('GIT_')));

const tempDirs = [];

function makeTempRepo() {
  const dir = mkdtempSync(join(tmpdir(), 'monsport-checklog-'));
  tempDirs.push(dir);
  execFileSync('git', ['init'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
  execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
  execFileSync('git', ['config', 'user.name', 'Test'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
  writeFileSync(join(dir, 'a.txt'), 'v1\n');
  execFileSync('git', ['add', 'a.txt'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
  execFileSync('git', ['commit', '-m', 'init'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
  return dir;
}

afterEach(() => {
  while (tempDirs.length) rmSync(tempDirs.pop(), { recursive: true, force: true });
});

describe('check-log', () => {
  test('parses failed test names from vitest output with and without project tags', () => {
    const sample = [
      ' RUN  v5.0.4 D:/MON-Sport',
      ' FAIL  |api| src/modules/auth/google-auth.e2e.test.ts > Google Auth > AC-36: code check',
      'Error: expected 400, got 429',
      ' FAIL  |mobile| src/features/venues/VenueScreen.test.tsx > VenueScreen > AC-9: scroll',
      ' FAIL  harness/boundaries.test.mjs > allowed imports pass',
      ' FAIL  |api| src/modules/auth/google-auth.e2e.test.ts > Google Auth > AC-36: code check',
    ].join('\n');

    expect(parseVitestFailures(sample)).toEqual([
      'src/modules/auth/google-auth.e2e.test.ts > Google Auth > AC-36: code check',
      'src/features/venues/VenueScreen.test.tsx > VenueScreen > AC-9: scroll',
      'harness/boundaries.test.mjs > allowed imports pass',
    ]);
  });

  test('strips GitHub Actions job/step/timestamp prefixes (and optional BOM) from gh run view --log-failed', () => {
    const ghLog = [
      'check\tRun pnpm check\t\uFEFF2026-11-16T02:55:50.9395798Z  FAIL  |mobile| src/features/venues/VenueScreen.test.tsx > VenueScreen > AC-9: scroll',
      'check\tUNKNOWN STEP\t2026-11-16T02:55:51.0000000Z  FAIL  |api| src/modules/auth/google-auth.e2e.test.ts > Google Auth > AC-31: timing',
    ].join('\n');

    expect(parseVitestFailures(ghLog)).toEqual([
      'src/features/venues/VenueScreen.test.tsx > VenueScreen > AC-9: scroll',
      'src/modules/auth/google-auth.e2e.test.ts > Google Auth > AC-31: timing',
    ]);
  });

  test('computes deterministic tree hash from working tree without touching real index or GIT_INDEX_FILE', () => {
    const dir = makeTempRepo();
    const realIndexBefore = readFileSync(join(dir, '.git', 'index'));
    const h1 = computeTreeHash(dir, { ...cleanEnv, GIT_INDEX_FILE: join(dir, '.git', 'nonexistent-hook-index') });
    expect(h1).toMatch(/^[0-9a-f]{40}$/);

    writeFileSync(join(dir, 'untracked.txt'), 'hello\n');
    const h2 = computeTreeHash(dir, { ...cleanEnv, GIT_INDEX_FILE: join(dir, '.git', 'nonexistent-hook-index') });
    expect(h2).toMatch(/^[0-9a-f]{40}$/);
    expect(h2).not.toBe(h1);

    rmSync(join(dir, 'untracked.txt'));
    const h3 = computeTreeHash(dir, cleanEnv);
    expect(h3).toBe(h1);
    expect(readFileSync(join(dir, '.git', 'index'))).toEqual(realIndexBefore);
  });

  test('computes state key from root, working tree, index tree, and HEAD; returns null on failure', () => {
    const dir = makeTempRepo();
    const k1 = computeStateKey(dir, cleanEnv);
    expect(typeof k1).toBe('string');
    const [root1, work1, index1, head1] = k1.split('|');
    expect(root1).toBe(resolve(dir));
    expect(work1).toBe(computeTreeHash(dir, cleanEnv));
    expect(index1).toMatch(/^[0-9a-f]{40}$/);
    expect(head1).toMatch(/^[0-9a-f]{40}$/);

    writeFileSync(join(dir, 'a.txt'), 'v2\n');
    const k2 = computeStateKey(dir, cleanEnv);
    const [, work2, index2, head2] = k2.split('|');
    expect(k2).not.toBe(k1);
    expect(work2).not.toBe(work1);
    expect(index2).toBe(index1);
    expect(head2).toBe(head1);

    execFileSync('git', ['add', 'a.txt'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    const k3 = computeStateKey(dir, cleanEnv);
    const [, work3, index3, head3] = k3.split('|');
    expect(k3).not.toBe(k2);
    expect(work3).toBe(work2);
    expect(index3).not.toBe(index2);
    expect(head3).toBe(head2);

    execFileSync('git', ['commit', '-m', 'v2'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    const k4 = computeStateKey(dir, cleanEnv);
    const [, work4, index4, head4] = k4.split('|');
    expect(k4).not.toBe(k3);
    expect(work4).toBe(work3);
    expect(index4).toBe(index3);
    expect(head4).not.toBe(head3);

    const nonGit = mkdtempSync(join(tmpdir(), 'monsport-nongit-'));
    tempDirs.push(nonGit);
    expect(computeStateKey(nonGit, cleanEnv)).toBe(null);

    const emptyRepo = mkdtempSync(join(tmpdir(), 'monsport-empty-'));
    tempDirs.push(emptyRepo);
    execFileSync('git', ['init'], { cwd: emptyRepo, env: cleanEnv, stdio: 'ignore' });
    expect(computeStateKey(emptyRepo, cleanEnv)).toBe(null);

    const baseBranch = execFileSync('git', ['rev-parse', '--abbrev-ref', 'HEAD'], { cwd: dir, env: cleanEnv, encoding: 'utf8' }).trim();
    execFileSync('git', ['checkout', '-b', 'side'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    writeFileSync(join(dir, 'a.txt'), 'side\n');
    execFileSync('git', ['commit', '-am', 'side'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    execFileSync('git', ['checkout', baseBranch], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    writeFileSync(join(dir, 'a.txt'), 'main\n');
    execFileSync('git', ['commit', '-am', 'main'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    spawnSync('git', ['merge', 'side'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    expect(computeStateKey(dir, cleanEnv)).toBe(null);
  });

  test('resolves log path from MONSPORT_CHECK_LOG, then LOCALAPPDATA, then HOME', () => {
    expect(checkLogPath({ MONSPORT_CHECK_LOG: '/tmp/custom.jsonl', LOCALAPPDATA: '/local' })).toBe('/tmp/custom.jsonl');
    expect(checkLogPath({ LOCALAPPDATA: '/local', HOME: '/home/u' })).toBe(join('/local', 'monsport', 'check.jsonl'));
    expect(checkLogPath({ HOME: '/home/u' })).toBe(join('/home/u', '.local', 'monsport', 'check.jsonl'));
  });

  test('buildCheckEntry writes key and defaults key to null', () => {
    const now = new Date('2026-11-21T10:00:00.000Z');
    const t1 = 'a'.repeat(40);
    expect(buildCheckEntry({ ok: true, tree: t1, key: '/repo|a|b|c', now })).toEqual({
      at: '2026-11-21T10:00:00.000Z',
      tree: t1,
      key: '/repo|a|b|c',
      ok: true,
      failedSteps: [],
      failedTests: [],
    });
    expect(buildCheckEntry({ ok: true, tree: t1, now }).key).toBe(null);
  });

  test('writes one JSON line with tree hash, optional key, failedSteps, and failedTests', () => {
    const dir = makeTempRepo();
    const logFile = join(dir, 'logs', 'check.jsonl');
    const now = new Date('2026-11-21T10:00:00.000Z');
    const stateKey = computeStateKey(dir, cleanEnv);
    const res = recordCheckResult({
      root: dir,
      ok: false,
      failedSteps: ['tests'],
      testOutput: ' FAIL  |harness| harness/boundaries.test.mjs > allowed imports pass\n',
      env: { ...cleanEnv, CI: '', MONSPORT_CHECK_LOG: logFile },
      now,
      key: stateKey,
    });

    expect(res.written).toBe(true);
    const lines = readFileSync(logFile, 'utf8').trim().split('\n');
    expect(lines).toHaveLength(1);
    const parsed = JSON.parse(lines[0]);
    expect(parsed).toEqual(
      buildCheckEntry({
        ok: false,
        failedSteps: ['tests'],
        testOutput: ' FAIL  |harness| harness/boundaries.test.mjs > allowed imports pass\n',
        tree: parsed.tree,
        key: stateKey,
        now,
      }),
    );
    expect(parsed.tree).toMatch(/^[0-9a-f]{40}$/);
    expect(parsed.key).toBe(stateKey);
    expect(parsed.failedTests).toEqual(['harness/boundaries.test.mjs > allowed imports pass']);
  });

  test('recordCheckResult uses explicit tree without recomputing from git', () => {
    const nonGit = mkdtempSync(join(tmpdir(), 'monsport-nongit-log-'));
    tempDirs.push(nonGit);
    const logFile = join(nonGit, 'check.jsonl');
    const explicitTree = 'b'.repeat(40);
    const res = recordCheckResult({
      root: nonGit,
      ok: true,
      tree: explicitTree,
      key: `${nonGit}|${explicitTree}|${'1'.repeat(40)}|${'2'.repeat(40)}`,
      env: { ...cleanEnv, CI: '', MONSPORT_CHECK_LOG: logFile },
    });

    expect(res.written).toBe(true);
    expect(res.entry.tree).toBe(explicitTree);
  });

  test('does not write when CI is set', () => {
    const dir = makeTempRepo();
    const logFile = join(dir, 'ci.jsonl');
    const res = recordCheckResult({
      root: dir,
      ok: true,
      failedSteps: [],
      testOutput: '',
      env: { ...cleanEnv, CI: 'true', MONSPORT_CHECK_LOG: logFile },
    });
    expect(res).toEqual({ written: false, reason: 'ci' });
  });

  test('swallows write errors so check result never changes', () => {
    const dir = makeTempRepo();
    const blocker = join(dir, 'not-a-dir');
    writeFileSync(blocker, 'file');
    const badLog = join(blocker, 'check.jsonl');
    const res = recordCheckResult({
      root: dir,
      ok: true,
      failedSteps: [],
      testOutput: '',
      env: { ...cleanEnv, CI: '', MONSPORT_CHECK_LOG: badLog },
    });
    expect(res.written).toBe(false);
    expect(res.reason).toBe('error');
  });

  test('lastResultFor matches by key, isolates same tree with different key, and returns null for null or missing key', () => {
    const t1 = 'a'.repeat(40);
    const k1 = `/repo|${t1}|${'1'.repeat(40)}|${'2'.repeat(40)}`;
    const k2 = `/repo|${t1}|${'3'.repeat(40)}|${'4'.repeat(40)}`;

    const failAfterPass = [
      JSON.stringify({ tree: t1, key: k1, ok: true }),
      JSON.stringify({ tree: t1, key: k2, ok: false }),
      JSON.stringify({ tree: t1, key: k1, ok: false }),
    ].join('\n');
    expect(lastResultFor(k1, failAfterPass)).toBe(false);

    const passAfterFail = [
      JSON.stringify({ tree: t1, key: k1, ok: false }),
      JSON.stringify({ tree: t1, key: k1, ok: true }),
    ].join('\n');
    expect(lastResultFor(k1, passAfterFail)).toBe(true);

    const sameTreeDifferentKeys = [
      JSON.stringify({ tree: t1, key: k1, ok: true }),
    ].join('\n');
    expect(lastResultFor(k2, sameTreeDifferentKeys)).toBe(null);

    const treeOnlyLegacyEntry = JSON.stringify({ tree: k1, ok: true });
    expect(lastResultFor(k1, treeOnlyLegacyEntry)).toBe(null);

    expect(lastResultFor(`/repo|${t1}|${'5'.repeat(40)}|${'6'.repeat(40)}`, passAfterFail)).toBe(null);
    expect(lastResultFor(k1, '')).toBe(null);
    expect(lastResultFor(null, JSON.stringify({ tree: t1, key: null, ok: true }))).toBe(null);
    expect(lastResultFor(undefined, JSON.stringify({ tree: t1, ok: true }))).toBe(null);

    const withBrokenLines = [
      'not json',
      JSON.stringify({ tree: t1, key: k1, ok: true }),
      '{broken',
      '',
    ].join('\n');
    expect(lastResultFor(k1, withBrokenLines)).toBe(true);
  });

  const makeKey = (root = '/repo', work = 'a'.repeat(40), index = '1'.repeat(40), head = '2'.repeat(40)) =>
    `${root}|${work}|${index}|${head}`;
  const fixedNowMs = Date.parse('2026-11-29T03:00:00.000Z');
  const freshAt = '2026-11-29T02:50:00.000Z';

  test('stagedMatchesDisk returns true only when tracked files match index and no ignored file is staged', () => {
    const dir = makeTempRepo();
    expect(stagedMatchesDisk(dir, cleanEnv)).toBe(true);

    writeFileSync(join(dir, 'a.txt'), 'v2\n');
    expect(stagedMatchesDisk(dir, cleanEnv)).toBe(false);

    execFileSync('git', ['add', 'a.txt'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    expect(stagedMatchesDisk(dir, cleanEnv)).toBe(true);

    rmSync(join(dir, 'a.txt'));
    expect(stagedMatchesDisk(dir, cleanEnv)).toBe(false);

    execFileSync('git', ['checkout', '--', 'a.txt'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    writeFileSync(join(dir, '.gitignore'), 'ignored.txt\n');
    writeFileSync(join(dir, 'ignored.txt'), 'secret\n');
    execFileSync('git', ['add', '-f', 'ignored.txt'], { cwd: dir, env: cleanEnv, stdio: 'ignore' });
    expect(stagedMatchesDisk(dir, cleanEnv)).toBe(false);

    const nonGit = mkdtempSync(join(tmpdir(), 'monsport-nongit-staged-'));
    tempDirs.push(nonGit);
    expect(stagedMatchesDisk(nonGit, cleanEnv)).toBe(false);
  });

  test('lastResultForFiles returns true when root, work tree, and head match and only the index tree differs', () => {
    const w1 = 'a'.repeat(40);
    const h1 = '2'.repeat(40);
    const log = JSON.stringify({ at: freshAt, key: makeKey('/repo|work', w1, '1'.repeat(40), h1), ok: true });
    expect(lastResultForFiles(makeKey('/repo|work', w1, '9'.repeat(40), h1), log, fixedNowMs)).toBe(true);
  });

  test('lastResultForFiles returns null when the work tree, head, or root differs', () => {
    const w1 = 'a'.repeat(40);
    const w2 = 'b'.repeat(40);
    const idx1 = '1'.repeat(40);
    const h1 = '2'.repeat(40);
    const h2 = '3'.repeat(40);
    const log = JSON.stringify({ at: freshAt, key: makeKey('/repo', w1, idx1, h1), ok: true });

    expect(lastResultForFiles(makeKey('/repo', w2, idx1, h1), log, fixedNowMs)).toBe(null);
    expect(lastResultForFiles(makeKey('/repo', w1, idx1, h2), log, fixedNowMs)).toBe(null);
    expect(lastResultForFiles(makeKey('/other', w1, idx1, h1), log, fixedNowMs)).toBe(null);
  });

  test('lastResultForFiles returns the newest matching entry when multiple entries exist', () => {
    const w1 = 'a'.repeat(40);
    const w2 = 'b'.repeat(40);
    const h1 = '2'.repeat(40);
    const failAfterPass = [
      JSON.stringify({ at: freshAt, key: makeKey('/repo', w1, '1'.repeat(40), h1), ok: true }),
      JSON.stringify({ at: freshAt, key: makeKey('/repo', w2, '1'.repeat(40), h1), ok: true }),
      JSON.stringify({ at: freshAt, key: makeKey('/repo', w1, '3'.repeat(40), h1), ok: false }),
    ].join('\n');
    expect(lastResultForFiles(makeKey('/repo', w1, '9'.repeat(40), h1), failAfterPass, fixedNowMs)).toBe(false);

    const passAfterFail = [
      JSON.stringify({ at: freshAt, key: makeKey('/repo', w1, '1'.repeat(40), h1), ok: false }),
      JSON.stringify({ at: freshAt, key: makeKey('/repo', w1, '3'.repeat(40), h1), ok: true }),
    ].join('\n');
    expect(lastResultForFiles(makeKey('/repo', w1, '9'.repeat(40), h1), passAfterFail, fixedNowMs)).toBe(true);
  });

  test('lastResultForFiles ignores entries whose at is missing, invalid, or older than maxAgeMs', () => {
    const w1 = 'a'.repeat(40);
    const h1 = '2'.repeat(40);
    const key = makeKey('/repo', w1, '1'.repeat(40), h1);
    const queryKey = makeKey('/repo', w1, '9'.repeat(40), h1);

    const freshLog = JSON.stringify({ at: freshAt, key, ok: true });
    expect(lastResultForFiles(queryKey, freshLog, fixedNowMs)).toBe(true);

    const oldLog = JSON.stringify({ at: '2026-11-29T02:29:00.000Z', key, ok: true });
    expect(lastResultForFiles(queryKey, oldLog, fixedNowMs)).toBe(null);

    const missingAtLog = JSON.stringify({ key, ok: true });
    expect(lastResultForFiles(queryKey, missingAtLog, fixedNowMs)).toBe(null);

    const invalidAtLog = JSON.stringify({ at: 'not-a-date', key, ok: true });
    expect(lastResultForFiles(queryKey, invalidAtLog, fixedNowMs)).toBe(null);

    const nonStringAtLog = JSON.stringify({ at: fixedNowMs, key, ok: true });
    expect(lastResultForFiles(queryKey, nonStringAtLog, fixedNowMs)).toBe(null);

    const freshThenStale = [
      JSON.stringify({ at: freshAt, key, ok: true }),
      JSON.stringify({ at: '2026-11-29T02:29:00.000Z', key, ok: false }),
      JSON.stringify({ key, ok: false }),
    ].join('\n');
    expect(lastResultForFiles(queryKey, freshThenStale, fixedNowMs)).toBe(true);
  });

  test('lastResultForFiles returns null for null, undefined, empty, or malformed keys and skips non-JSON lines', () => {
    const w1 = 'a'.repeat(40);
    const h1 = '2'.repeat(40);
    const validLog = JSON.stringify({ at: freshAt, key: makeKey('/repo', w1, '1'.repeat(40), h1), ok: true });

    expect(lastResultForFiles(null, validLog, fixedNowMs)).toBe(null);
    expect(lastResultForFiles(undefined, validLog, fixedNowMs)).toBe(null);
    expect(lastResultForFiles('', validLog, fixedNowMs)).toBe(null);
    expect(lastResultForFiles('|||', JSON.stringify({ at: freshAt, key: '|||', ok: true }), fixedNowMs)).toBe(null);
    expect(
      lastResultForFiles(
        makeKey('/repo', 'A'.repeat(40), '1'.repeat(40), h1),
        JSON.stringify({ at: freshAt, key: makeKey('/repo', 'A'.repeat(40), '1'.repeat(40), h1), ok: true }),
        fixedNowMs,
      ),
    ).toBe(null);

    const withBrokenLines = [
      'not json',
      JSON.stringify({ at: freshAt, key: null, ok: false }),
      validLog,
      '{broken',
      '',
    ].join('\n');
    expect(lastResultForFiles(makeKey('/repo', w1, '9'.repeat(40), h1), withBrokenLines, fixedNowMs)).toBe(true);
  });

  test('readCheckLog returns the log text or empty string when missing', () => {
    const dir = makeTempRepo();
    const missingLog = join(dir, 'missing.jsonl');
    expect(readCheckLog({ MONSPORT_CHECK_LOG: missingLog }, dir)).toBe('');

    const existingLog = join(dir, 'check.jsonl');
    writeFileSync(existingLog, '{"ok":true}\n', 'utf8');
    expect(readCheckLog({ MONSPORT_CHECK_LOG: existingLog }, dir)).toBe('{"ok":true}\n');
  });
});
