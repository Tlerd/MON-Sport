// Proves scripts/skill-usage.mjs: it reads Claude Code and Antigravity session logs, counts how often
// each skill and agent was used, and lists the known ones that no session used.

import { expect, test } from 'vitest';
import { agyEvents, claudeEvents, parseDays, summarize } from '../scripts/skill-usage.mjs';

const ts = '2026-11-20T10:00:00Z';
const toolUse = (name, input) =>
  JSON.stringify({ timestamp: ts, message: { content: [{ type: 'tool_use', name, input }] } });

test('Claude: a Skill call counts its skill, without the plugin prefix', () => {
  expect(claudeEvents(toolUse('Skill', { skill: 'ba-kit:feature-brief' }))).toEqual([
    { kind: 'skill', name: 'feature-brief', at: Date.parse(ts) },
  ]);
});

test('Claude: a Read of a SKILL.md counts that skill, with either slash', () => {
  expect(claudeEvents(toolUse('Read', { file_path: 'D:\\MON-Sport\\.agents\\skills\\verify-flow\\SKILL.md' }))).toEqual([
    { kind: 'skill', name: 'verify-flow', at: Date.parse(ts) },
  ]);
});

test('Claude: an Agent call counts its subagent type', () => {
  expect(claudeEvents(toolUse('Agent', { subagent_type: 'reviewer', prompt: 'x' }))).toEqual([
    { kind: 'agent', name: 'reviewer', at: Date.parse(ts) },
  ]);
});

test('Claude: a slash command typed by the user counts as a skill', () => {
  const line = JSON.stringify({
    timestamp: ts,
    type: 'user',
    message: { content: '<command-name>/verify-flow</command-name>' },
  });
  expect(claudeEvents(line)).toEqual([{ kind: 'skill', name: 'verify-flow', at: Date.parse(ts), slash: true }]);
});

test('Claude: text that only mentions a SKILL.md path counts nothing', () => {
  const line = JSON.stringify({ timestamp: ts, message: { content: [{ type: 'text', text: 'see .agents/skills/ste/SKILL.md' }] } });
  expect(claudeEvents(line)).toEqual([]);
  expect(claudeEvents('not json')).toEqual([]);
});

test('agy: a read of a SKILL.md, a subagent, and a swarm each count', () => {
  const step = (calls) => JSON.stringify({ created_at: ts, tool_calls: calls });
  const line = step([
    { name: 'view_file', args: { AbsolutePath: '"D:\\\\MON-Sport\\\\.agents\\\\skills\\\\sre-ops\\\\SKILL.md"' } },
    { name: 'read_file', args: { Path: '"D:\\\\MON-Sport\\\\.agents\\\\skills\\\\ste\\\\SKILL.md"' } },
    { name: 'invoke_subagent', args: { TypeName: '"research"' } },
    { name: 'swarm', args: {} },
    { name: 'read_file', args: { Path: '"D:\\\\MON-Sport\\\\REVIEW.md"' } },
  ]);
  expect(agyEvents(line)).toEqual([
    { kind: 'skill', name: 'sre-ops', at: Date.parse(ts) },
    { kind: 'skill', name: 'ste', at: Date.parse(ts) },
    { kind: 'agent', name: 'research', at: Date.parse(ts) },
    { kind: 'agent', name: 'swarm', at: Date.parse(ts) },
  ]);
});

test('summarize: counts uses and sessions, sorts by sessions, and lists unused known names', () => {
  const at = Date.parse(ts);
  const sessions = [
    { tool: 'claude', events: [{ kind: 'skill', name: 'a', at }, { kind: 'skill', name: 'a', at }] },
    { tool: 'agy', events: [{ kind: 'skill', name: 'a', at }, { kind: 'skill', name: 'b', at }] },
    { tool: 'claude', events: [{ kind: 'skill', name: 'b', at: at - 90 * 86400000 }] },
  ];
  const rows = summarize(sessions, { skill: ['a', 'b', 'c'] }, at - 30 * 86400000);
  expect(rows.map((r) => [r.name, r.sessions, r.uses, r.claude, r.agy])).toEqual([
    ['a', 2, 3, 1, 1],
    ['b', 1, 1, 0, 1],
    ['c', 0, 0, 0, 0],
  ]);
});

test('summarize: a slash command counts only when it names a known skill', () => {
  const at = Date.parse(ts);
  const sessions = [{ tool: 'claude', events: [{ kind: 'skill', name: 'compact', at, slash: true }, { kind: 'skill', name: 'a', at, slash: true }] }];
  expect(summarize(sessions, { skill: ['a'] }, 0).map((r) => [r.name, r.sessions])).toEqual([['a', 1]]);
});

test('parseDays: 30 by default, a positive number when given, and an error otherwise', () => {
  expect(parseDays(['node', 'x'])).toBe(30);
  expect(parseDays(['node', 'x', '--days', '7'])).toBe(7);
  expect(parseDays(['node', 'x', '--days=14'])).toBe(14);
  for (const bad of [['--days'], ['--days', 'abc'], ['--days', '0'], ['--days', '-3'], ['--days=abc'], ['--days=']]) {
    expect(() => parseDays(['node', 'x', ...bad])).toThrow('--days needs a positive number');
  }
});
