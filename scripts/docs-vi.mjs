#!/usr/bin/env node
// Keeps docs/vi as the Vietnamese translation of docs/en (ADR 0010). Agents read and edit docs/en only.
// Each docs/vi file starts with a stamp that holds the hash of the docs/en file it was translated from.
//
//   node scripts/docs-vi.mjs --check          lists missing, stale, and orphan vi files; exit 1 when any (pnpm check)
//   node scripts/docs-vi.mjs [en paths...]    translates the stale and missing files (or the named ones) and removes orphans
//   node scripts/docs-vi.mjs --stamp <paths>  marks vi files current without a translation, after a hand port of a vi edit
//
// The translator is agy on Hydrogen (scripts/agy-run.mjs). When every agy model is out of quota (exit 4),
// it is Claude Code on Haiku. DOCS_VI_JOBS sets how many files translate at once (default 4).

import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const EN = 'docs/en';
const VI = 'docs/vi';
const HAIKU = 'claude-haiku-5-5';
const HYDROGEN = 'gemini-4-hydrogen-medium';
const STAMP = /<!-- vi: translated from docs\/en\/\S+ sha256:([0-9a-f]{12})\. Edit the English file, then run pnpm docs:vi\. -->\r?\n/;
const FRONTMATTER = /^---\r?\n[\s\S]*?\r?\n---\r?\n/;

export const enHash = (text) => createHash('sha256').update(text.replace(/\r\n/g, '\n')).digest('hex').slice(0, 12);

export const stamp = (rel, hash) =>
  `<!-- vi: translated from docs/en/${rel} sha256:${hash}. Edit the English file, then run pnpm docs:vi. -->`;

const splitFrontmatter = (text) => {
  const head = FRONTMATTER.exec(text)?.[0] ?? '';
  return [head, text.slice(head.length)];
};

export const stampedHash = (text) => {
  const [, body] = splitFrontmatter(text);
  return body.startsWith('<!-- vi:') ? (STAMP.exec(body)?.[1] ?? null) : null;
};

/** Puts the stamp first, or right after YAML frontmatter, in place of any old stamp. */
export function withStamp(text, rel, hash) {
  const [head, body] = splitFrontmatter(text);
  const rest = body.startsWith('<!-- vi:') ? body.replace(STAMP, '') : body;
  return `${head}${stamp(rel, hash)}\n${rest}`;
}

/** Compares the en and vi trees, given as maps from a path under docs/en or docs/vi to the file text. */
export function docsStatus(enFiles, viFiles) {
  const missing = [];
  const stale = [];
  for (const [rel, text] of Object.entries(enFiles)) {
    if (!(rel in viFiles)) missing.push(rel);
    else if (stampedHash(viFiles[rel]) !== enHash(text)) stale.push(rel);
  }
  const orphan = Object.keys(viFiles).filter((rel) => !(rel in enFiles));
  return { missing: missing.sort(), stale: stale.sort(), orphan: orphan.sort() };
}

/** A vi file without a stamp may hold text a person wrote, so only a stamped orphan is removed. */
export const removableOrphans = (orphans, viFiles) => orphans.filter((rel) => stampedHash(viFiles[rel] ?? '') !== null);

/** Turns the translator output into the vi file: stamp, no code fence wrapper. Relative links work as is: both trees have the same paths. */
export function finishTranslation(output, rel, hash) {
  const body = output.replace(/^\s*```(?:markdown|md)?\r?\n([\s\S]*?)\r?\n```\s*$/, '$1').trimEnd();
  return withStamp(`${body}\n`, rel, hash);
}

function markdownFiles(dir) {
  const base = join(root, dir);
  if (!existsSync(base)) return {};
  const files = {};
  const walk = (folder) => {
    for (const entry of readdirSync(folder, { withFileTypes: true })) {
      const path = join(folder, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (entry.name.endsWith('.md')) files[relative(base, path).replace(/\\/g, '/')] = readFileSync(path, 'utf8');
    }
  };
  walk(base);
  return files;
}

export function translatePrompt(source, target, language) {
  return [
    `Translate the Markdown file ${source} into ${language}. Write the whole translation to ${target}, and change no other file.`,
    'Keep the Markdown structure, headings, tables, lists, and line breaks.',
    'Keep unchanged: code, inline code, commands, file paths, URLs, identifiers such as AC-1, BR-3, UC-2, F-004,',
    'and names of tables, types, fields, roles, and routes. Translate prose and table text only.',
    'Keep each domain term the same word in every place. Do not add, drop, or summarize content.',
    'Keep a verbatim quote of the owner in its original language.',
    'Write no comment of your own in the file. Do not run any command.',
  ].join('\n');
}

function run(command, args, env) {
  return new Promise((done) => {
    const child = spawn(command, args, { cwd: root, env: { ...process.env, ...env } });
    let output = '';
    child.stdout.on('data', (chunk) => (output += chunk));
    child.stderr.on('data', (chunk) => (output += chunk));
    child.on('close', (status) => done({ status: status ?? 1, output }));
  });
}

/** Runs one translation into `target` with agy on Hydrogen, then Haiku when agy is out of quota. Returns the model used. */
export async function translateFile(source, target, language) {
  mkdirSync(dirname(join(root, target)), { recursive: true });
  rmSync(join(root, target), { force: true });
  const prompt = translatePrompt(source, target, language);
  const agy = await run('node', ['scripts/agy-run.mjs', '--mode', 'accept-edits', '-p', prompt], { AGY_MODELS: HYDROGEN });
  if (agy.status === 0 && existsSync(join(root, target))) return HYDROGEN;
  const haiku = await run('claude', ['-p', prompt, '--model', HAIKU, '--permission-mode', 'acceptEdits', '--allowedTools', 'Read,Write']);
  if (haiku.status === 0 && existsSync(join(root, target))) return HAIKU;
  throw new Error(`no translation of ${source}\nagy: ${agy.output.slice(-600)}\nhaiku: ${haiku.output.slice(-600)}`);
}

async function pool(items, jobs, work) {
  const queue = [...items];
  const failures = [];
  await Promise.all(
    Array.from({ length: Math.min(jobs, queue.length) }, async () => {
      while (queue.length) {
        const item = queue.shift();
        await work(item).catch((error) => failures.push(error.message));
      }
    }),
  );
  return failures;
}

function report({ missing, stale, orphan }) {
  const lines = [
    ...missing.map((rel) => `missing ${VI}/${rel}`),
    ...stale.map((rel) => `stale   ${VI}/${rel}`),
    ...orphan.map((rel) => `orphan  ${VI}/${rel}`),
  ];
  return `FAIL docs-vi: docs/vi is out of date with docs/en\n${lines.join('\n')}\nFix: run pnpm docs:vi (it translates with Hydrogen or Haiku).`;
}

async function main(argv) {
  const enFiles = markdownFiles(EN);
  const viFiles = markdownFiles(VI);
  const status = docsStatus(enFiles, viFiles);
  const named = argv.filter((arg) => !arg.startsWith('--')).map((arg) => arg.replace(/\\/g, '/').replace(/^docs\/(en|vi)\//, ''));

  if (argv.includes('--check')) {
    if (!status.missing.length && !status.stale.length && !status.orphan.length) return 0;
    console.error(report(status));
    return 1;
  }

  if (argv.includes('--stamp')) {
    for (const rel of named) {
      const text = viFiles[rel];
      if (text === undefined || enFiles[rel] === undefined) throw new Error(`no pair for ${rel}`);
      const unstamped = text.startsWith('<!-- vi:') ? text.replace(STAMP, '') : text;
      writeFileSync(join(root, VI, rel), withStamp(unstamped, rel, enHash(enFiles[rel])));
    }
    return 0;
  }

  const removable = removableOrphans(status.orphan, viFiles);
  for (const rel of removable) rmSync(join(root, VI, rel));
  for (const rel of status.orphan.filter((rel) => !removable.includes(rel))) {
    console.error(`kept ${VI}/${rel}: no stamp and no ${EN}/${rel}. Port it to ${EN}/ or remove it by hand.`);
  }
  const todo = named.length ? named : [...status.missing, ...status.stale];
  const failures = await pool(todo, Number(process.env.DOCS_VI_JOBS || 4), async (rel) => {
    const model = await translateFile(`${EN}/${rel}`, `${VI}/${rel}`, 'Vietnamese');
    const target = join(root, VI, rel);
    writeFileSync(target, finishTranslation(readFileSync(target, 'utf8'), rel, enHash(enFiles[rel])));
    console.log(`translated ${VI}/${rel} (${model})`);
  });
  for (const failure of failures) console.error(`FAIL ${failure}`);
  return failures.length ? 1 : 0;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  main(process.argv.slice(2)).then((code) => process.exit(code));
}
