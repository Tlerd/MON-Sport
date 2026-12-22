// Proves the pure parts of scripts/pr-open.mjs and scripts/review-post.mjs.

import { expect, test } from 'vitest';
import { allowedPaths, buildBody, missingArgs, parseArgs } from '../scripts/pr-open.mjs';
import { buildComment, lastMarker, sameHead, stripNoise } from '../scripts/review-post.mjs';

test('allowedPaths collapses a prefix to its folder and drops duplicates', () => {
  expect(allowedPaths(['docs/vi/a.md', 'docs/vi/b/c.md', 'scripts/x.mjs'], ['docs/vi'])).toEqual(['docs/vi/', 'scripts/x.mjs']);
  expect(allowedPaths(['b.md', 'a.md'])).toEqual(['a.md', 'b.md']);
});

test('buildBody starts with the attribution lines and lists each path in backticks', () => {
  const body = buildBody({
    login: 'Tlerd',
    name: 'tlerd',
    threadUrl: 'https://example.test/t',
    step: 'No brief.',
    paths: ['scripts/a.mjs'],
    changes: ['one', 'two'],
    tested: 'pnpm check passes',
    risk: 'low',
  });
  const lines = body.split('\n');
  expect(lines[0]).toBe('<!-- claude-projects-attribution: {"github_login":"Tlerd"} -->');
  expect(lines[1]).toBe('_Requested by **tlerd** · [project thread](https://example.test/t)_');
  expect(body).toContain('- `scripts/a.mjs`');
  expect(body).toContain('- one\n- two');
});

test('parseArgs reads flag pairs and missingArgs names each absent required flag', () => {
  expect(parseArgs(['--title', 'T', '--risk', 'low'])).toEqual({ title: 'T', risk: 'low' });
  expect(missingArgs({ title: 'T' })).toContain('login');
  expect(missingArgs({ title: 'T' })).not.toContain('title');
});

test('lastMarker reads the last marker, and sameHead accepts a short or full sha', () => {
  const text = '<!-- review head=abc1234 high=1 medium=0 -->\nlater\n<!-- review head=def5678 high=0 medium=0 -->';
  expect(lastMarker(text)).toEqual({ head: 'def5678', high: 0, medium: 0 });
  expect(lastMarker('none')).toBeNull();
  expect(sameHead({ head: 'def5678' }, `def5678${'0'.repeat(33)}`)).toBe(true);
  expect(sameHead({ head: 'def5678' }, 'abc1234')).toBe(false);
  expect(sameHead(null, 'abc1234')).toBe(false);
});

test('buildComment drops agy noise, keeps the findings, and ends with the marker', () => {
  const output = '0 high, 0 medium, 1 low\nfinding text\n<!-- review head=abc1234 high=0 medium=0 -->\nagy-run: ran on gemini-4-neon-high\nexit 0';
  expect(stripNoise(output)).not.toContain('agy-run');
  const comment = buildComment(output, 'checked each finding');
  expect(comment).toContain('finding text');
  expect(comment).toContain('Last review (session model): checked each finding');
  expect(comment.trim().split('\n').at(-1)).toBe('<!-- review head=abc1234 high=0 medium=0 -->');
});

test('parseArgs reads --key=value, and buildBody adds the Issue and AC sections only when given', () => {
  expect(parseArgs(['--base=feat/1-1-x', '--title', 'T'])).toEqual({ base: 'feat/1-1-x', title: 'T' });
  const base = { login: 'a', name: 'a', threadUrl: 'u', step: 's', paths: ['x'], changes: ['c'], tested: 't', risk: 'r' };
  expect(buildBody(base)).not.toContain('## Acceptance criteria');
  const full = buildBody({ ...base, issue: 'Closes #1', ac: ['AC-1: a'] });
  expect(full).toContain('Closes #1');
  expect(full).toContain('- [ ] AC-1: a');
});

test('sameHead refuses an empty or too short head', () => {
  expect(sameHead({ head: 'def5678' }, '')).toBe(false);
  expect(sameHead({ head: 'def5678' }, 'd')).toBe(false);
});
