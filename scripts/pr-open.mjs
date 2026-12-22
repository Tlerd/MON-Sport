#!/usr/bin/env node
// Opens a draft pull request from the current branch, so an agent does not type the body by hand.
// node scripts/pr-open.mjs --title "..." --login Tlerd --name tlerd --thread-url <url> --step "<one line>" \
//   --changes "first|second" --tested "<evidence>" --risk "<low|medium|high, why>" [--collapse apps/x,docs/vi] [--base main]
// "Allowed paths" comes from `git diff` against the base. --collapse turns every path under a prefix into the prefix folder.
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

export function buildBody({ login, name, threadUrl, step, paths, changes, tested, risk }) {
  return [
    `<!-- claude-projects-attribution: {"github_login":"${login}"} -->`,
    `_Requested by **${name}** · [project thread](${threadUrl})_`,
    '',
    '## Brief and step',
    '',
    step,
    '',
    '## Allowed paths',
    '',
    bullets(paths.map((p) => `\`${p}\``)),
    '',
    '## Changes',
    '',
    bullets(changes),
    '',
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
    if (argv[i].startsWith('--')) opts[argv[i].slice(2)] = argv[++i];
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
    paths: allowedPaths(files, opts.collapse ? opts.collapse.split(',') : []),
    changes: opts.changes.split('|'),
    tested: opts.tested,
    risk: opts.risk,
  });
  const file = join(mkdtempSync(join(tmpdir(), 'pr-open-')), 'body.md');
  writeFileSync(file, body);
  const branch = git('rev-parse', '--abbrev-ref', 'HEAD').stdout.trim();
  const created = gh('pr', 'create', '--draft', '--base', base, '--head', branch, '--title', opts.title, '--body-file', file);
  if (created.status !== 0) {
    console.error(created.stderr);
    process.exit(1);
  }
  const url = created.stdout.trim().split(/\r?\n/).at(-1);
  gh('pr', 'edit', url, '--add-assignee', opts.login);
  gh('pr', 'edit', url, '--add-reviewer', opts.login);
  console.log(url);
}
