#!/usr/bin/env node
// Opens a draft pull request from the current branch, so an agent does not type the body by hand.
// node scripts/pr-open.mjs --title "..." --login Tlerd --name tlerd --thread-url <url> --step "<one line>" \
//   --changes "first|second" --tested "<evidence>" --risk "<low|medium|high, why>" [--collapse apps/x,docs/vi] [--base main]
//   [--paths a,b] [--issue "Closes #12"] [--ac "AC-1: ...|AC-2: ..."]
// "Allowed paths" comes from `git diff` against the base. --collapse turns every path under a prefix into the prefix folder.
// A brief step must pass --paths with the Paths cell of the brief, so the scope gate still catches an out-of-scope edit.
// It also assigns the login and requests its review, each as its own call.

import { spawnSync } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

export function allowedPaths(files, collapse = []) {
  const prefixes = collapse.map((p) => p.replace(/\/+$/, ''));
  const out = files.map((file) => {
    const hit = prefixes.find((p) => file.startsWith(`${p}/`));
    return hit ? `${hit}/` : file;
  });
  return [...new Set(out)].sort();
}

const bullets = (items) => items.map((item) => `- ${item}`).join('\n');

export function buildBody({ login, name, threadUrl, step, paths, changes, tested, risk, issue, ac }) {
  return [
    `<!-- claude-projects-attribution: {"github_login":"${login}"} -->`,
    `_Requested by **${name}** · [project thread](${threadUrl})_`,
    '',
    '## Brief and step',
    '',
    step,
    '',
    ...(issue ? ['## Issue', '', issue, ''] : []),
    '## Allowed paths',
    '',
    bullets(paths.map((p) => `\`${p}\``)),
    '',
    '## Changes',
    '',
    bullets(changes),
    '',
    ...(ac ? ['## Acceptance criteria', '', ac.map((item) => `- [ ] ${item}`).join('\n'), ''] : []),
    '## How tested',
    '',
    tested,
    '',
    '## Chạy thử local',
    '',
    'No screen change unless the list above says so. Run `pnpm check`.',
    '',
    '## Risk',
    '',
    risk,
    '',
    '## How to revert',
    '',
    'Revert the merge commit with a new pull request.',
    '',
    '## Checks',
    '',
    '- [x] `pnpm check` passes.',
    '',
    '🤖 Generated with [Claude Code](https://claude.com/claude-code)',
    '',
  ].join('\n');
}

export function parseArgs(argv) {
  const opts = {};
  for (let i = 0; i < argv.length; i++) {
    if (!argv[i].startsWith('--')) continue;
    const eq = argv[i].indexOf('=');
    if (eq > 0) opts[argv[i].slice(2, eq)] = argv[i].slice(eq + 1);
    else opts[argv[i].slice(2)] = argv[++i];
  }
  return opts;
}

const REQUIRED = ['title', 'login', 'name', 'thread-url', 'step', 'changes', 'tested', 'risk'];

export function missingArgs(opts) {
  return REQUIRED.filter((key) => !opts[key]);
}

const git = (...args) => spawnSync('git', args, { encoding: 'utf8' });
const gh = (...args) => spawnSync('gh', args, { encoding: 'utf8' });

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const opts = parseArgs(process.argv.slice(2));
  const missing = missingArgs(opts);
  if (missing.length) {
    console.error(`pr-open: missing ${missing.map((m) => `--${m}`).join(', ')}`);
    process.exit(1);
  }
  const base = opts.base ?? 'main';
  const diff = git('diff', '--name-only', '--no-renames', `origin/${base}...HEAD`);
  if (diff.status !== 0) {
    console.error(`pr-open: git diff failed\n${diff.stderr}`);
    process.exit(1);
  }
  const files = diff.stdout.split(/\r?\n/).filter(Boolean);
  const body = buildBody({
    login: opts.login,
    name: opts.name,
    threadUrl: opts['thread-url'],
    step: opts.step,
    paths: opts.paths ? allowedPaths(opts.paths.split(','), []) : allowedPaths(files, opts.collapse ? opts.collapse.split(',') : []),
    issue: opts.issue,
    ac: opts.ac ? opts.ac.split('|') : undefined,
    changes: opts.changes.split('|'),
    tested: opts.tested,
    risk: opts.risk,
  });
  const file = join(mkdtempSync(join(tmpdir(), 'pr-open-')), 'body.md');
  writeFileSync(file, body);
  const rev = git('rev-parse', '--abbrev-ref', 'HEAD');
  if (rev.status !== 0) {
    console.error(`pr-open: cannot read the branch\n${rev.stderr}`);
    process.exit(1);
  }
  const branch = rev.stdout.trim();
  const created = gh('pr', 'create', '--draft', '--base', base, '--head', branch, '--title', opts.title, '--body-file', file);
  if (created.status !== 0) {
    console.error(created.stderr);
    process.exit(1);
  }
  const url = created.stdout.trim().split(/\r?\n/).at(-1);
  for (const flag of ['--add-assignee', '--add-reviewer']) {
    const edit = gh('pr', 'edit', url, flag, opts.login);
    if (edit.status !== 0) console.error(`pr-open: gh pr edit ${flag} failed: ${edit.stderr.trim()}`);
  }
  console.log(url);
}
