// Runs Antigravity (`agy`) with model fallback: `node scripts/agy-run.mjs [--strong-only] <agy args>`.
// Claude Code (Opus) plans and gives the last review before a merge; an agent merges with scripts/merge.mjs.
// agy codes on MODELS (Hydrogen first, then the Claude models) and reviews on STRONG (Neon, then Opus).
// The Gemini models share one quota, so a Gemini fallback after Hydrogen or Neon would fail the same way.
// It runs each model at the effort in its name (`-medium` or `-high`). When a model is out of quota, the same run
// starts again on the next model of the list. Any other result, pass or fail, ends the run.
// `--strong-only` keeps a Reviewer run on STRONG: it fails rather than review on a weaker one.
// AGY_MODELS and AGY_REVIEW_MODELS (comma-separated) replace MODELS and STRONG.
// Past the weekly line of the Claude usage guard (94%, USAGE_STOP_PERCENT), it drops every claude-* model and
// keeps running on the Gemini models, so agy goes on when Claude is out (owner, 2026-11-20).
// `--check-usage` only reports that line, and exits 0.
// Exit 4 means every model of the list is out of quota: wait for a reset, or let Claude Code code on Sonnet or Haiku.

import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const parseList = (raw) => raw.split(',').map((model) => model.trim()).filter(Boolean);

export const DEFAULT_MODELS =
  'gemini-4-hydrogen-high,claude-sonnet-5-5-medium,claude-opus-5-5-high,claude-sonnet-5-5-high';
export const DEFAULT_REVIEW_MODELS = 'gemini-4-neon-high,claude-opus-5-5-high';

export function resolveModels(env = process.env) {
  return {
    models: parseList(env.AGY_MODELS || DEFAULT_MODELS),
    strong: parseList(env.AGY_REVIEW_MODELS || DEFAULT_REVIEW_MODELS),
  };
}

export const { models: MODELS, strong: STRONG } = resolveModels(process.env);

const QUOTA = /RESOURCE_EXHAUSTED|quota|\b429\b|rate.?limit|usage limit|too many requests|exhausted/i;
const TAIL_LINES = 20;

const STATE_FILE = join(process.env.USAGE_GUARD_DIR || join(homedir(), '.claude', 'usage-guard'), 'state.json');
const STOP_PERCENT = Number(process.env.USAGE_STOP_PERCENT || 94);
export const OUT_OF_QUOTA = 4;

const notClaude = (model) => !/^claude-/.test(model);

export function activeLists(lists, claudeStop) {
  return claudeStop ? { models: lists.models.filter(notClaude), strong: lists.strong.filter(notClaude) } : lists;
}

// Returns the reason to stop, or null. A window counts only while its reset time is in the future.
export function weeklyStop(state, now, stopPercent = STOP_PERCENT) {
  const week = state?.rate_limits?.seven_day;
  if (typeof week?.used_percentage !== 'number' || !(week.resets_at > now)) return null;
  if (week.used_percentage < stopPercent) return null;
  return `weekly usage ${Math.round(week.used_percentage)}% (stop line ${stopPercent}%). Claude resets at ${new Date(week.resets_at * 1000).toISOString()}`;
}

function readState() {
  try {
    return JSON.parse(readFileSync(STATE_FILE, 'utf8'));
  } catch {
    return null;
  }
}

export function buildArgs(args, model) {
  const kept = [];
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--model' || args[i] === '--effort') i++;
    else if (args[i] !== '--strong-only' && !/^--(model|effort)=/.test(args[i])) kept.push(args[i]);
  }
  return [...kept, '--model', model, '--effort', model.match(/-(low|medium|high)$/)?.[1] ?? 'high'];
}

// agy reports its own quota error on stderr, at the end. The task output on stdout can quote a 429
// from a test, so it never counts.
export const quotaText = ({ stderr }) => String(stderr ?? '').trimEnd().split(/\r?\n/).slice(-TAIL_LINES).join('\n');

export const hitQuota = ({ status, output }) => status !== 0 && QUOTA.test(output);

export function runWithFallback(args, run, lists = { models: MODELS, strong: STRONG }) {
  const strongOnly = args.includes('--strong-only');
  const models = strongOnly ? lists.strong : lists.models;
  if (!models.length) {
    return { status: 1, output: strongOnly ? 'agy-run: no model in AGY_REVIEW_MODELS' : 'agy-run: no model in AGY_MODELS' };
  }
  for (const model of models) {
    const result = run(buildArgs(args, model));
    if (!hitQuota(result)) return { ...result, model };
    process.stderr.write(`agy-run: ${model} is out of quota. Next model.\n`);
  }
  return { status: OUT_OF_QUOTA, output: `agy-run: every model is out of quota: ${models.join(', ')}` };
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const stop = weeklyStop(readState(), Math.floor(Date.now() / 1000));
  if (stop) process.stderr.write(`agy-run: Claude is past its line: ${stop}. Running on the Gemini models only.\n`);
  if (process.argv.includes('--check-usage')) process.exit(0);
  const lists = activeLists({ models: MODELS, strong: STRONG }, stop);
  const result = runWithFallback(process.argv.slice(2), (args) => {
    const r = spawnSync('agy', args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
    process.stdout.write(r.stdout ?? '');
    process.stderr.write(r.stderr ?? '');
    return { status: r.status ?? 1, output: quotaText(r) };
  }, lists);
  if (result.model) process.stderr.write(`agy-run: ran on ${result.model}\n`);
  else process.stderr.write(`${result.output}\n`);
  // Exit 4 means only "every model is out of quota". An exit 4 of agy itself becomes 1.
  process.exit(result.model && result.status === OUT_OF_QUOTA ? 1 : result.status);
}
