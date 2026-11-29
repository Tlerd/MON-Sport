// Proves scripts/frontmatter.mjs: the frontmatter of each agent and skill file is YAML that a strict
// parser (GitHub, Antigravity) reads, not only the lenient parser of Claude Code.

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';
import { frontmatterFailures } from '../scripts/frontmatter.mjs';

test('a plain value with a colon and a space fails and names the key', () => {
  const text = '---\nname: x\ndescription: Use for apps/api: NestJS modules\n---\nbody';
  const [failure] = frontmatterFailures('a.md', text);
  expect(failure).toContain('a.md:3');
  expect(failure).toContain('description');
});

test('a plain value with " #" fails, because YAML reads the rest as a comment', () => {
  expect(frontmatterFailures('a.md', '---\ndescription: run step #2 first\n---\n')).toHaveLength(1);
});

test('quoted, folded, and simple values pass', () => {
  const text = [
    '---',
    'name: tester',
    'description: "Use after a coder finishes: pnpm check"',
    "summary: 'a: b'",
    'notes: >-',
    '  folded: text',
    'tools: Read, Glob, Grep',
    'url: https://example.com/a',
    '---',
  ].join('\n');
  expect(frontmatterFailures('a.md', text)).toEqual([]);
});

test('a file with no frontmatter fails', () => {
  expect(frontmatterFailures('a.md', '# Title')[0]).toContain('no frontmatter');
});

test('every tracked agent and skill file has strict frontmatter', () => {
  const files = execFileSync('git', ['ls-files', '.claude/agents/*.md', '.agents/skills/*/SKILL.md', '.claude/skills/*/SKILL.md'], {
    encoding: 'utf8',
  })
    .split('\n')
    .filter(Boolean);
  expect(files.length).toBeGreaterThan(5);
  const failures = files.flatMap((file) => frontmatterFailures(file, readFileSync(file, 'utf8')));
  expect(failures).toEqual([]);
});

test('a plain value that ends with a colon fails', () => {
  expect(frontmatterFailures('a.md', '---\ndescription: note:\n---\n')).toHaveLength(1);
  expect(frontmatterFailures('a.md', '---\ndescription: note:   \n---\n')).toHaveLength(1);
});
