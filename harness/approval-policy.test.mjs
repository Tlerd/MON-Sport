import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from 'vitest';
import { decide, matchesPath, parsePolicy, policyBlockers, requirementsFor } from '../scripts/approval-policy.mjs';

const HEAD = 'abc1234def5678abc1234def5678abc1234def56';
const pr = (more = {}) => ({ headRefOid: HEAD, comments: [], ...more });

test('AC-1: parsePolicy returns null policy and no errors for empty or null text', () => {
  expect(parsePolicy(null)).toEqual({ policy: null, errors: [] });
  expect(parsePolicy(undefined)).toEqual({ policy: null, errors: [] });
  expect(parsePolicy('')).toEqual({ policy: null, errors: [] });
  expect(parsePolicy('   \n\t ')).toEqual({ policy: null, errors: [] });
});

test('AC-1: parsePolicy reports invalid JSON and non-object roots', () => {
  const badJson = parsePolicy('{not json');
  expect(badJson.policy).toBeNull();
  expect(badJson.errors).toHaveLength(1);

  for (const text of ['null', '[]', '"text"', '123']) {
    const res = parsePolicy(text);
    expect(res.policy).toBeNull();
    expect(res.errors.length).toBeGreaterThan(0);
  }
});

test('AC-1: parsePolicy validates mode, rules, rule name, paths, and require items', () => {
  const broken = parsePolicy(
    JSON.stringify({
      mode: 'warn',
      rules: [
        { name: '', paths: [], require: ['unknown'] },
        { name: 'ok', paths: 'scripts/', require: ['human', 'bogus'] },
        { paths: ['AGENTS.md', 42], require: 'rule-review' },
      ],
    }),
  );
  expect(broken.policy).toBeNull();
  expect(broken.errors.length).toBeGreaterThanOrEqual(6);

  const nonArrayRules = parsePolicy(JSON.stringify({ mode: 'observe', rules: {} }));
  expect(nonArrayRules.policy).toBeNull();
  expect(nonArrayRules.errors).toHaveLength(1);
});

test('AC-1: parsePolicy accepts valid observe and enforce policies', () => {
  const valid = {
    mode: 'enforce',
    rules: [{ name: 'harness', paths: ['scripts/', 'AGENTS.md'], require: ['human', 'rule-review'] }],
  };
  expect(parsePolicy(JSON.stringify(valid))).toEqual({ policy: valid, errors: [] });
});

test('AC-1: real .github/approval-policy.json parses with no errors', () => {
  const raw = readFileSync(join(import.meta.dirname, '..', '.github', 'approval-policy.json'), 'utf8');
  const parsed = parsePolicy(raw);
  expect(parsed.errors).toEqual([]);
  expect(parsed.policy).not.toBeNull();
});

test('AC-2: matchesPath matches folder prefixes ending in slash and exact files without globs', () => {
  expect(matchesPath('scripts/', 'scripts/merge.mjs')).toBe(true);
  expect(matchesPath('scripts/', 'scripts/nested/helper.mjs')).toBe(true);
  expect(matchesPath('scripts/', 'scripts-other/merge.mjs')).toBe(false);
  expect(matchesPath('AGENTS.md', 'AGENTS.md')).toBe(true);
  expect(matchesPath('AGENTS.md', 'docs/AGENTS.md')).toBe(false);
  expect(matchesPath('AGENTS.md', 'AGENTS.md.bak')).toBe(false);
  expect(matchesPath('scripts/*.mjs', 'scripts/merge.mjs')).toBe(false);
});

test('AC-2: requirementsFor returns triggered requirements across overlapping rules and handles null policy', () => {
  expect(requirementsFor(null, ['scripts/merge.mjs'])).toEqual([]);

  const policy = {
    mode: 'observe',
    rules: [
      { name: 'harness', paths: ['scripts/', 'AGENTS.md'], require: ['human'] },
      { name: 'critical-scripts', paths: ['scripts/'], require: ['rule-review', 'human'] },
      { name: 'money', paths: ['apps/api/src/modules/finance/'], require: ['rule-review'] },
    ],
  };

  expect(requirementsFor(policy, ['README.md'])).toEqual([]);
  expect(requirementsFor(policy, ['scripts/merge.mjs', 'README.md'])).toEqual([
    { requirement: 'human', rule: 'harness', files: ['scripts/merge.mjs'] },
    { requirement: 'rule-review', rule: 'critical-scripts', files: ['scripts/merge.mjs'] },
    { requirement: 'human', rule: 'critical-scripts', files: ['scripts/merge.mjs'] },
  ]);
});

test('AC-3: policyBlockers enforces human flag and formats up to first 3 files', () => {
  const reqs = [
    {
      requirement: 'human',
      rule: 'harness',
      files: ['scripts/a.mjs', 'scripts/b.mjs', 'scripts/c.mjs', 'scripts/d.mjs'],
    },
  ];
  expect(policyBlockers(pr(), reqs, { human: false })).toEqual([
    'harness changes scripts/a.mjs, scripts/b.mjs, scripts/c.mjs need the owner: the owner merges with node scripts/merge.mjs <n> --human',
  ]);
  expect(policyBlockers(pr(), reqs, { human: true })).toEqual([]);
});

test('AC-3: policyBlockers enforces trusted rule-review markers and review-accepted for current head', () => {
  const reqs = [{ requirement: 'rule-review', rule: 'finance', files: ['apps/api/src/modules/finance/x.ts'] }];
  const sha7 = HEAD.slice(0, 7);
  const expected = `finance changes need a clean rule-review marker for head ${sha7}; run skill rule-review`;

  expect(policyBlockers(pr(), reqs, { human: false })).toEqual([expected]);

  const rr = (head = HEAD, high = 0, medium = 0, authorAssociation = 'OWNER') => ({
    authorAssociation,
    body: `<!-- rule-review head=${head} high=${high} medium=${medium} -->`,
  });

  expect(policyBlockers(pr({ comments: [rr('0000000aaaa')] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [rr(HEAD, 1, 0)] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [rr(HEAD, 0, 1)] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [rr(HEAD, 0, 0, 'NONE')] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [rr(HEAD, 0, 0, 'CONTRIBUTOR')] }), reqs)).toEqual([expected]);

  expect(policyBlockers(pr({ comments: [rr(sha7, 0, 0, 'COLLABORATOR')] }), reqs)).toEqual([]);
  expect(policyBlockers(pr({ comments: [rr(HEAD, 0, 2), rr(HEAD, 0, 0)] }), reqs)).toEqual([]);
  expect(policyBlockers(pr({ comments: [rr(HEAD, 0, 0), rr(HEAD, 0, 2)] }), reqs)).toEqual([expected]);

  const accepted = { authorAssociation: 'MEMBER', body: `<!-- review-accepted head=${sha7} -->` };
  expect(policyBlockers(pr({ comments: [rr(HEAD, 0, 1), accepted] }), reqs)).toEqual([]);
  expect(policyBlockers(pr({ comments: [{ authorAssociation: 'NONE', body: accepted.body }] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [{ authorAssociation: 'OWNER', body: '<!-- review-accepted head=0000000 -->' }] }), reqs)).toEqual([expected]);
});

test('AC-4: decide enforces policy blockers in enforce mode and observes them otherwise', () => {
  const base = ['base blocker'];
  const policy = ['policy blocker'];

  expect(decide(base, policy, 'enforce')).toEqual({
    blockers: ['base blocker', 'policy blocker'],
    observed: [],
  });
  expect(decide(base, policy, 'observe')).toEqual({
    blockers: ['base blocker'],
    observed: ['policy blocker'],
  });
  expect(decide(base, policy, null)).toEqual({
    blockers: ['base blocker'],
    observed: ['policy blocker'],
  });
  expect(decide(base, [], undefined)).toEqual({
    blockers: ['base blocker'],
    observed: [],
  });
});
