// The one verification command: `pnpm check`.
// A passing step prints nothing. A failing step prints its last lines only.
// `--hook` is for an agent stop hook: it skips a clean tree and a plan-mode session, and exits 2 on failure.
// `--pre-commit` reuses a pass of the last 30 minutes when the staged snapshot equals the tested files and HEAD is the same, and still scans secrets.

import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { connect } from 'node:net';
import { delimiter, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { acquire, lockPath } from './check-lock.mjs';
import {
  computeStateKey,
  lastResultFor,
  lastResultForFiles,
  readCheckLog,
  recordCheckResult,
  stagedMatchesDisk,
} from './check-log.mjs';
import { DOC_LIMITS, sizeFailures } from './doc-size.mjs';
import { hookSkips } from './hook-skip.mjs';
import { INSTALL_HINT, scan } from './secret-scan.mjs';

const MAX_LINES = 60;
const root = fileURLToPath(new URL('..', import.meta.url));
const hook = process.argv.includes('--hook');
const preCommit = process.argv.includes('--pre-commit');
const SECRET_MISSING_WARN = `WARN secrets: gitleaks is not installed, so no secret scan ran. CI still scans. ${INSTALL_HINT}`;

function secretFailure(status, output) {
  // Only a leak gets the secret hint. An error (a policy break, a git failure, a config gitleaks cannot load) says its own cause.
  const hint =
    status === 'leak'
      ? '\nFix: remove the secret and read it from an environment variable. For public test data, add an allowlist entry with a reason to .gitleaks.toml.'
      : '';
  return `FAIL secrets: gitleaks (${status})\n${output}${hint}`;
}

const isWorktree = statSync(join(root, '.git'), { throwIfNoEntry: false })?.isFile() ?? false;
const testDbName = isWorktree
  ? `monsport_test_${createHash('sha1').update(root.toLowerCase()).digest('hex').slice(0, 8)}`
  : 'monsport_test';

const env = {
  ...process.env,
  PATH: join(root, 'node_modules', '.bin') + delimiter + process.env.PATH,
  NO_COLOR: '1',
  DATABASE_URL: process.env.DATABASE_URL ?? `postgresql://monsport:monsport@localhost:55432/${testDbName}`,
};

// A hung step must fail with a message, not block for an hour. The slowest step (tests) takes about 100 s.
const STEP_TIMEOUT_MS = 8 * 60 * 1000;

function run(command) {
  const result = spawnSync(command, {
    cwd: root,
    env,
    shell: true,
    encoding: 'utf8',
    timeout: STEP_TIMEOUT_MS,
    killSignal: 'SIGKILL',
  });
  const timedOut = result.error?.code === 'ETIMEDOUT';
  const note = timedOut ? `\nTIMEOUT after ${STEP_TIMEOUT_MS / 1000} s. See docs/en/van-hanh/2026/11/2026-11-02-known-issues.md.` : '';
  return { ok: result.status === 0 && !timedOut, output: `${result.stdout ?? ''}${result.stderr ?? ''}${note}` };
}

let hookInput;
let treeIsClean = false;
if (hook) {
  hookInput = JSON.parse(readFileSync(0, 'utf8') || '{}');
  treeIsClean = run('git status --porcelain').output.trim() === '';
  if (hookSkips(hookInput, treeIsClean)) process.exit(0);
}

const stateKey = computeStateKey(root);

if (hook) {
  const treePassed = !process.env.CI && lastResultFor(stateKey, readCheckLog()) === true;
  if (hookSkips(hookInput, treeIsClean, treePassed)) process.exit(0);
}

if (preCommit && !process.env.CI && stagedMatchesDisk(root) && lastResultForFiles(stateKey, readCheckLog()) === true) {
  const { status, output } = scan({ cwd: root, config: join(root, '.gitleaks.toml') });
  if (status === 'ok') {
    console.log('check ok: these files already passed; secrets');
    process.exit(0);
  }
  if (status === 'missing') {
    console.log('check ok: these files already passed');
    console.error(SECRET_MISSING_WARN);
    process.exit(0);
  }
  console.error(secretFailure(status, output));
  process.exit(1);
}

// In hook mode, try the lock once with no wait: exit 0 only when another live check holds the same stateKey.
// A lock is stale after 30 min, longer than any normal check, so a live slow run is never taken over.
let release;
try {
  release = await acquire(lockPath(root), {
    key: stateKey,
    timeoutMs: hook ? 0 : 25 * 60 * 1000,
    onWait: hook ? undefined : (pid) => console.error(`Waiting for another pnpm check in this checkout (pid ${pid})`),
  });
} catch (error) {
  if (hook && error?.pid != null) {
    if (stateKey && error.key === stateKey) {
      console.error(`check: another pnpm check is running in this checkout (pid ${error.pid}); the Stop hook leaves the result to it`);
      process.exit(0);
    }
    console.error(`check: another pnpm check (pid ${error.pid}) is running on a different state; run pnpm check when it ends`);
    process.exit(2);
  }
  console.error(`check: ${error.message}. Run pnpm check again when that run ends.`);
  process.exit(hook ? 2 : 1);
}
process.on('exit', release);
for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, () => process.exit(130));

// Locally the API tests need the Postgres of `pnpm db:start`. A reboot stops it, so start it here.
// CI and a set DATABASE_URL bring their own database.
const portOpen = (port) =>
  new Promise((resolve) => {
    const socket = connect({ host: 'localhost', port }, () => resolve(socket.end() && true));
    socket.on('error', () => resolve(false));
  });
if (!process.env.CI && !process.env.DATABASE_URL && !(await portOpen(55432))) {
  const { ok, output } = run('node scripts/db-local.mjs');
  if (!ok) console.error(`The local database did not start:\n${output.trim()}`);
}

const sourceDirs = ['apps', 'packages'].filter((dir) => existsSync(join(root, dir)));
const hasRustApi = existsSync(join(root, 'apps/api-rs/Cargo.toml'));
const steps = [
  ['tests', 'vitest run --reporter=dot'],
  ...(sourceDirs.length
    ? [
        ['types', 'pnpm -r --if-present run typecheck'],
        ['boundaries', `depcruise ${sourceDirs.join(' ')} --output-type err-long`],
      ]
    : []),
  ...(hasRustApi
    ? [
        ['rust-fmt', 'cargo fmt --manifest-path apps/api-rs/Cargo.toml --check'],
        ['rust-clippy', 'cargo clippy --manifest-path apps/api-rs/Cargo.toml --all-targets -- -D warnings'],
        ['rust-tests', 'cargo test --manifest-path apps/api-rs/Cargo.toml -- --test-threads=1'],
      ]
    : []),
];

const failures = [];

{
  const { ok, output } = run('node scripts/gen-map.mjs --check');
  if (!ok) failures.push(output.trim());
}

{
  const { ok, output } = run('node scripts/docs-vi.mjs --check');
  if (!ok) failures.push(output.trim());
}

// Every session reads these files, so they stay short.
for (const [file, limit] of Object.entries(DOC_LIMITS)) {
  if (!existsSync(join(root, file))) continue;
  failures.push(...sizeFailures(file, readFileSync(join(root, file), 'utf8'), limit));
}

// Secrets in the staged and the unstaged changes. In GitHub Actions the job "secrets" scans the commits instead.
// The gate is GITHUB_ACTIONS, not CI: some agent shells set CI, and the scan must still run there.
const warnings = [];
let secretsScanned = false;
if (!process.env.GITHUB_ACTIONS) {
  const { status, output } = scan({ cwd: root, config: join(root, '.gitleaks.toml') });
  secretsScanned = status === 'ok';
  if (status === 'missing') {
    warnings.push(SECRET_MISSING_WARN);
  } else if (status !== 'ok') {
    failures.push(secretFailure(status, output));
  }
}

// A package without a "typecheck" script would pass the types step unchecked.
const unchecked = sourceDirs
  .flatMap((dir) => readdirSync(join(root, dir)).map((name) => `${dir}/${name}/package.json`))
  .filter((file) => existsSync(join(root, file)))
  .filter((file) => !JSON.parse(readFileSync(join(root, file), 'utf8')).scripts?.typecheck);
if (unchecked.length) {
  failures.push(
    `FAIL types: no "typecheck" script in ${unchecked.join(', ')}\n` +
      'Fix: add a "typecheck" script to that package, for example "tsc --noEmit".',
  );
}

const failedSteps = [];
let testOutput = '';

for (const [name, command] of steps) {
  const { ok, output } = run(command);
  if (name === 'tests') testOutput = output;
  if (ok) continue;
  failedSteps.push(name);
  const lines = output.trimEnd().split(/\r?\n/);
  const cut = lines.length > MAX_LINES ? [`... ${lines.length - MAX_LINES} earlier lines cut`] : [];
  failures.push([`FAIL ${name}: ${command}`, ...cut, ...lines.slice(-MAX_LINES)].join('\n'));
}

const keyAfter = computeStateKey(root);
recordCheckResult({
  root,
  ok: failures.length === 0,
  failedSteps,
  testOutput,
  tree: keyAfter ? keyAfter.split('|').at(-3) : undefined,
  key: stateKey && stateKey === keyAfter ? stateKey : null,
});

if (failures.length === 0) {
  if (!hook) {
    console.log(`check ok: ${[...steps.map(([name]) => name), ...(secretsScanned ? ['secrets'] : [])].join(', ')}`);
    for (const warning of warnings) console.error(warning);
  }
  release();
  process.exit(0);
}

console.error(failures.join('\n\n'));
release();
process.exit(hook ? 2 : 1);
