// Appends one JSON line per local `pnpm check` run so the pre-commit hook can reuse a pass and a flaky test shows up
// (a fail and a pass on the same working-tree hash). Never writes in CI and never changes `check.mjs` exit code.

import { spawnSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { appendFileSync, mkdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const GIT_TIMEOUT_MS = 15_000;
const ANSI = /\x1b\[[0-9;]*m/g;
const SHA1_HEX = /^[0-9a-f]{40}$/;

export function checkLogPath(env = process.env, fallbackRoot = ROOT) {
  if (env.MONSPORT_CHECK_LOG) return env.MONSPORT_CHECK_LOG;
  const base = env.LOCALAPPDATA ?? join(env.HOME ?? fallbackRoot, '.local');
  return join(base, 'monsport', 'check.jsonl');
}

const GH_LOG_PREFIX = /^[^\t\r\n]+\t[^\t\r\n]+\t\uFEFF?\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z\s*/;

export function parseVitestFailures(output = '') {
  const clean = String(output).replace(ANSI, '');
  const lines = clean.split(/\r?\n/).map((line) => line.replace(GH_LOG_PREFIX, ''));
  const seen = new Set();
  const detailed = [];
  for (const line of lines) {
    const match = /^\s*FAIL\s+(?:\|[^|\r\n]+\|\s+)?(.+?\s+>\s+.+?)\s*$/.exec(line);
    if (!match) continue;
    const name = match[1].trim();
    if (!seen.has(name)) {
      seen.add(name);
      detailed.push(name);
    }
  }
  if (detailed.length > 0) return detailed;
  const files = [];
  for (const line of lines) {
    const match = /^\s*FAIL\s+(?:\|[^|\r\n]+\|\s+)?([^\s>]+(?:\.[cm]?[jt]sx?))\s*$/.exec(line);
    if (!match) continue;
    const file = match[1].trim();
    if (!seen.has(file)) {
      seen.add(file);
      files.push(file);
    }
  }
  return files;
}

function runGitHash(args, cwd, env) {
  try {
    const res = spawnSync('git', args, { cwd, env, encoding: 'utf8', timeout: GIT_TIMEOUT_MS });
    if (res.status !== 0) return null;
    const hash = (res.stdout ?? '').trim();
    return SHA1_HEX.test(hash) ? hash : null;
  } catch {
    return null;
  }
}

export function computeTreeHash(cwd = ROOT, env = process.env) {
  const tempIndex = join(tmpdir(), `monsport-idx-${process.pid}-${randomUUID()}`);
  const gitEnv = { ...env, GIT_INDEX_FILE: tempIndex };
  try {
    const add = spawnSync('git', ['add', '-A'], { cwd, env: gitEnv, encoding: 'utf8', timeout: GIT_TIMEOUT_MS });
    if (add.status !== 0) return null;
    return runGitHash(['write-tree'], cwd, gitEnv);
  } catch {
    return null;
  } finally {
    rmSync(tempIndex, { force: true });
  }
}

export function computeStateKey(cwd = ROOT, env = process.env) {
  try {
    const resolvedRoot = resolve(cwd);
    const workTree = computeTreeHash(resolvedRoot, env);
    if (!workTree) return null;
    const indexTree = runGitHash(['write-tree'], resolvedRoot, env);
    if (!indexTree) return null;
    const head = runGitHash(['rev-parse', 'HEAD'], resolvedRoot, env);
    if (!head) return null;
    return `${resolvedRoot}|${workTree}|${indexTree}|${head}`;
  } catch {
    return null;
  }
}

export function buildCheckEntry({ ok, failedSteps = [], testOutput = '', tree = null, key = null, now = new Date() }) {
  return {
    at: now.toISOString(),
    tree,
    key,
    ok: Boolean(ok),
    failedSteps: [...failedSteps],
    failedTests: ok ? [] : parseVitestFailures(testOutput),
  };
}

export function recordCheckResult({
  root = ROOT,
  ok,
  failedSteps = [],
  testOutput = '',
  env = process.env,
  now = new Date(),
  tree,
  key = null,
} = {}) {
  if (env.CI) return { written: false, reason: 'ci' };
  try {
    const file = checkLogPath(env, root);
    const resolvedTree = tree === undefined ? computeTreeHash(root, env) : tree;
    const entry = buildCheckEntry({ ok, failedSteps, testOutput, tree: resolvedTree, key, now });
    mkdirSync(dirname(file), { recursive: true });
    appendFileSync(file, `${JSON.stringify(entry)}\n`, 'utf8');
    return { written: true, path: file, entry };
  } catch {
    return { written: false, reason: 'error' };
  }
}

export function readCheckLog(env = process.env, root = ROOT) {
  try {
    return readFileSync(checkLogPath(env, root), 'utf8');
  } catch {
    return '';
  }
}

function findLastResult(text, matches) {
  const lines = String(text ?? '').split(/\r?\n/);
  for (let i = lines.length - 1; i >= 0; i--) {
    const line = lines[i].trim();
    if (!line) continue;
    try {
      const entry = JSON.parse(line);
      if (entry && typeof entry === 'object' && matches(entry)) {
        return entry.ok ?? null;
      }
    } catch {
      continue;
    }
  }
  return null;
}

function parseFilesKey(key) {
  if (typeof key !== 'string' || key === '') return null;
  const parts = key.split('|');
  if (parts.length < 4) return null;
  const head = parts.at(-1);
  const indexTree = parts.at(-2);
  const workTree = parts.at(-3);
  const root = parts.slice(0, -3).join('|');
  if (!root || !SHA1_HEX.test(workTree) || !SHA1_HEX.test(indexTree) || !SHA1_HEX.test(head)) return null;
  return { root, workTree, indexTree, head };
}

export function stagedMatchesDisk(cwd = ROOT, env = process.env) {
  try {
    const diff = spawnSync('git', ['diff', '--quiet'], { cwd, env, encoding: 'utf8', timeout: GIT_TIMEOUT_MS });
    if (diff.error || diff.status !== 0) return false;
    const ignored = spawnSync('git', ['ls-files', '-z', '--cached', '--ignored', '--exclude-standard'], {
      cwd,
      env,
      encoding: 'utf8',
      timeout: GIT_TIMEOUT_MS,
    });
    if (ignored.error || ignored.status !== 0) return false;
    return (ignored.stdout ?? '') === '';
  } catch {
    return false;
  }
}

function isFreshEntry(entry, nowMs, maxAgeMs) {
  if (typeof entry.at !== 'string') return false;
  const atMs = Date.parse(entry.at);
  if (!Number.isFinite(atMs)) return false;
  return nowMs - atMs <= maxAgeMs;
}

export function lastResultFor(key, text) {
  if (key === null || key === undefined || key === '') return null;
  return findLastResult(text, (entry) => entry.key === key);
}

export function lastResultForFiles(key, text, now = Date.now(), maxAgeMs = 30 * 60 * 1000) {
  const target = parseFilesKey(key);
  if (!target) return null;
  const nowMs = Number(now);
  return findLastResult(text, (entry) => {
    if (!isFreshEntry(entry, nowMs, maxAgeMs)) return false;
    const candidate = parseFilesKey(entry.key);
    return (
      candidate !== null &&
      candidate.root === target.root &&
      candidate.workTree === target.workTree &&
      candidate.head === target.head
    );
  });
}
