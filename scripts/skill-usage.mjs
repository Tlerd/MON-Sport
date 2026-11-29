#!/usr/bin/env node
// Skill and agent usage meter: `node scripts/skill-usage.mjs [--days 30]` (`pnpm skills:usage`).
// Reads the session logs of Claude Code (~/.claude/projects/<this repo>*/*.jsonl, with the subagents/*.jsonl of each session) and of Antigravity
// (~/.gemini/antigravity-cli/brain/*/.system_generated/logs/transcript.jsonl, only those that name this repo).
// A use is a Skill call, a read of a SKILL.md, a slash command, or an agent call. A mention in text is not a use.
// It lists every known skill and agent of the repo, so a name with 0 sessions shows what nobody uses.
// It reads logs only on this machine and never sends them anywhere.

import { createReadStream, existsSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, join } from 'node:path';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';

const SKILL_PATH = /[\\/]skills[\\/]+([\w.-]+)[\\/]+SKILL\.md/;
const unquote = (value) => (typeof value === 'string' ? value.replace(/^"+|"+$/g, '') : '');

function parse(line) {
  try {
    return JSON.parse(line);
  } catch {
    return null;
  }
}

/** The uses in one line of a Claude Code session log. */
export function claudeEvents(line) {
  const record = parse(line);
  const at = Date.parse(record?.timestamp ?? '');
  const content = record?.message?.content;
  if (!record || Number.isNaN(at)) return [];
  if (typeof content === 'string') {
    const command = content.match(/<command-name>\/?([\w:.-]+)<\/command-name>/);
    return command ? [{ kind: 'skill', name: command[1].split(':').pop(), at, slash: true }] : [];
  }
  if (!Array.isArray(content)) return [];
  const events = [];
  for (const part of content) {
    if (part?.type !== 'tool_use') continue;
    const input = part.input ?? {};
    if (part.name === 'Skill' && input.skill) events.push({ kind: 'skill', name: String(input.skill).split(':').pop(), at });
    if ((part.name === 'Agent' || part.name === 'Task') && input.subagent_type) {
      events.push({ kind: 'agent', name: String(input.subagent_type), at });
    }
    const skill = part.name === 'Read' && String(input.file_path ?? '').match(SKILL_PATH);
    if (skill) events.push({ kind: 'skill', name: skill[1], at });
  }
  return events;
}

/** The uses in one step of an Antigravity transcript. */
export function agyEvents(line) {
  const record = parse(line);
  const at = Date.parse(record?.created_at ?? '');
  if (!record || Number.isNaN(at) || !Array.isArray(record.tool_calls)) return [];
  const events = [];
  for (const call of record.tool_calls) {
    const args = call?.args ?? {};
    const skill = (call.name === 'read_file' || call.name === 'view_file') && unquote(args.Path ?? args.AbsolutePath).match(SKILL_PATH);
    if (skill) events.push({ kind: 'skill', name: skill[1], at });
    if (call.name === 'invoke_subagent') events.push({ kind: 'agent', name: unquote(args.TypeName) || 'subagent', at });
    if (call.name === 'swarm') events.push({ kind: 'agent', name: 'swarm', at });
  }
  return events;
}

/**
 * One row per known or used name, sorted by sessions, then uses. Only events at or after `since` count.
 * A slash command counts only when it names a known skill, so built-in commands such as /compact do not.
 */
export function summarize(sessions, known, since) {
  const rows = new Map();
  const row = (kind, name) => {
    const key = `${kind}:${name}`;
    if (!rows.has(key)) rows.set(key, { kind, name, sessions: 0, uses: 0, claude: 0, agy: 0, last: 0 });
    return rows.get(key);
  };
  for (const [kind, names] of Object.entries(known)) for (const name of names) row(kind, name);
  for (const session of sessions) {
    const seen = new Set();
    for (const event of session.events) {
      if (event.at < since || (event.slash && !known.skill?.includes(event.name))) continue;
      const r = row(event.kind, event.name);
      r.uses += 1;
      r.last = Math.max(r.last, event.at);
      const key = `${event.kind}:${event.name}`;
      if (seen.has(key)) continue;
      seen.add(key);
      r.sessions += 1;
      r[session.tool] += 1;
    }
  }
  return [...rows.values()].sort((a, b) => b.sessions - a.sessions || b.uses - a.uses || a.name.localeCompare(b.name));
}

/** The value of `--days <n>` or `--days=<n>`: 30 when the flag is absent. Throws when the value is not a positive number. */
export function parseDays(argv) {
  const index = argv.findIndex((arg) => arg === '--days' || arg.startsWith('--days='));
  if (index < 0) return 30;
  const raw = argv[index].startsWith('--days=') ? argv[index].slice('--days='.length) : argv[index + 1] ?? '';
  const days = raw.trim() === '' ? Number.NaN : Number(raw);
  if (!Number.isFinite(days) || days <= 0) throw new Error(`--days needs a positive number, got "${raw}"`);
  return days;
}

async function readSession(file, toEvents) {
  const events = [];
  let named = false;
  const lines = createInterface({ input: createReadStream(file, 'utf8'), crlfDelay: Infinity });
  for await (const line of lines) {
    if (!named && /MON-Sport/i.test(line)) named = true;
    events.push(...toEvents(line));
  }
  return { events, named };
}

const listDir = (dir) => (existsSync(dir) ? readdirSync(dir, { withFileTypes: true }) : []);

function knownNames(root) {
  const skills = new Set();
  for (const base of ['.agents/skills', '.claude/skills']) {
    for (const d of listDir(join(root, base))) if (d.isDirectory() && existsSync(join(root, base, d.name, 'SKILL.md'))) skills.add(d.name);
  }
  const agents = listDir(join(root, '.claude/agents'))
    .filter((d) => d.name.endsWith('.md'))
    .map((d) => basename(d.name, '.md'));
  return { skill: [...skills], agent: agents };
}

async function main() {
  const root = fileURLToPath(new URL('..', import.meta.url));
  const days = parseDays(process.argv);
  const since = Date.now() - days * 86400000;
  const slug = root.replace(/[\\/]+$/, '').replace(/[:\\/.]/g, '-');
  const sessions = [];
  const claudeRoot = join(homedir(), '.claude', 'projects');
  for (const d of listDir(claudeRoot)) {
    if (!d.isDirectory() || !d.name.toLowerCase().startsWith(slug.toLowerCase())) continue;
    for (const f of listDir(join(claudeRoot, d.name))) {
      if (!f.name.endsWith('.jsonl')) continue;
      const { events } = await readSession(join(claudeRoot, d.name, f.name), claudeEvents);
      const subagents = join(claudeRoot, d.name, basename(f.name, '.jsonl'), 'subagents');
      for (const s of listDir(subagents)) {
        if (s.name.endsWith('.jsonl')) events.push(...(await readSession(join(subagents, s.name), claudeEvents)).events);
      }
      sessions.push({ tool: 'claude', events });
    }
  }
  const brain = join(homedir(), '.gemini', 'antigravity-cli', 'brain');
  for (const d of listDir(brain)) {
    const file = join(brain, d.name, '.system_generated', 'logs', 'transcript.jsonl');
    if (!existsSync(file)) continue;
    const session = await readSession(file, agyEvents);
    if (session.named) sessions.push({ tool: 'agy', events: session.events });
  }
  const rows = summarize(sessions, knownNames(root), since);
  const count = (tool) => sessions.filter((s) => s.tool === tool).length;
  console.log(`Skill and agent use in the last ${days} days (${count('claude')} Claude Code and ${count('agy')} agy sessions read)\n`);
  console.log('| Kind | Name | Sessions | Uses | Claude | agy | Last used |');
  console.log('|---|---|---|---|---|---|---|');
  for (const r of rows) {
    const last = r.last ? new Date(r.last).toISOString().slice(0, 10) : '-';
    console.log(`| ${r.kind} | ${r.name} | ${r.sessions} | ${r.uses} | ${r.claude} | ${r.agy} | ${last} |`);
  }
  const unused = rows.filter((r) => r.sessions === 0).map((r) => r.name);
  console.log(`\nUnused in ${days} days: ${unused.length ? unused.join(', ') : 'none'}`);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) await main();
