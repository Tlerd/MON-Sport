import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from 'vitest';
import { changedPaths, decide, matchesPath, parsePolicy, policyBlockers, requirementsFor, sameHead } from '../scripts/approval-policy.mjs';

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

test('AC-1: parsePolicy rejects empty require arrays', () => {
  const emptyRequire = parsePolicy(
    JSON.stringify({ mode: 'enforce', rules: [{ name: 'harness', paths: ['scripts/'], require: [] }] }),
  );
  expect(emptyRequire.policy).toBeNull();
  expect(emptyRequire.errors.length).toBeGreaterThan(0);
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

test('AC-2: real .github/approval-policy.json requires human and rule-review for harness, config, and admin paths', () => {
  const raw = readFileSync(join(import.meta.dirname, '..', '.github', 'approval-policy.json'), 'utf8');
  const { policy } = parsePolicy(raw);
  const reqs = requirementsFor(policy, [
    'vitest.config.mjs',
    '.gitleaks.toml',
    'package.json',
    'apps/api/src/modules/admin/x.ts',
  ]);
  expect(reqs).toEqual([
    { requirement: 'human', rule: 'harness', files: ['vitest.config.mjs', '.gitleaks.toml', 'package.json'] },
    {
      requirement: 'rule-review',
      rule: 'schema, money, concurrency, personal data',
      files: ['apps/api/src/modules/admin/x.ts'],
    },
  ]);

  const extra = requirementsFor(policy, [
    'apps/api/vitest.config.ts',
    'apps/mobile/vitest.config.ts',
    'apps/web/vitest.config.ts',
    'packages/client/vitest.config.ts',
    'packages/shared/vitest.config.ts',
    'osv-scanner.toml',
    '.zap/baseline.conf',
    'apps/api/src/modules/mcp/server.ts',
  ]);
  expect(extra).toEqual([
    {
      requirement: 'human',
      rule: 'harness',
      files: [
        'apps/api/vitest.config.ts',
        'apps/mobile/vitest.config.ts',
        'apps/web/vitest.config.ts',
        'packages/client/vitest.config.ts',
        'packages/shared/vitest.config.ts',
        'osv-scanner.toml',
        '.zap/baseline.conf',
      ],
    },
    {
      requirement: 'rule-review',
      rule: 'schema, money, concurrency, personal data',
      files: ['apps/api/src/modules/mcp/server.ts'],
    },
  ]);
});

test('AC-2: real .github/approval-policy.json matches apps/api-rs/ migrations and snake_case sensitive modules', () => {
  const raw = readFileSync(join(import.meta.dirname, '..', '.github', 'approval-policy.json'), 'utf8');
  const { policy } = parsePolicy(raw);
  expect(
    requirementsFor(policy, [
      'apps/api-rs/migrations/0001_init.sql',
      'apps/api-rs/src/modules/access_tokens/mod.rs',
      'apps/api-rs/src/modules/bookings/service.rs',
      'apps/api-rs/src/modules/database/deadlock.rs',
      'apps/api-rs/src/modules/venues/service.rs',
    ]),
  ).toEqual([
    {
      requirement: 'rule-review',
      rule: 'schema, money, concurrency, personal data',
      files: [
        'apps/api-rs/migrations/0001_init.sql',
        'apps/api-rs/src/modules/access_tokens/mod.rs',
        'apps/api-rs/src/modules/bookings/service.rs',
        'apps/api-rs/src/modules/database/deadlock.rs',
      ],
    },
  ]);
  expect(requirementsFor(policy, ['apps/api-rs/src/modules/access-tokens/mod.rs'])).toEqual([]);
});

test('AC-2: real .github/approval-policy.json covers export and retention modules', () => {
  const raw = readFileSync(join(import.meta.dirname, '..', '.github', 'approval-policy.json'), 'utf8');
  const { policy } = parsePolicy(raw);
  expect(
    requirementsFor(policy, [
      'apps/api-rs/src/modules/export/mod.rs',
      'apps/api-rs/src/modules/retention/mod.rs',
    ]),
  ).toEqual([
    {
      requirement: 'rule-review',
      rule: 'schema, money, concurrency, personal data',
      files: ['apps/api-rs/src/modules/export/mod.rs', 'apps/api-rs/src/modules/retention/mod.rs'],
    },
  ]);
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

test('AC-2: changedPaths returns both filename and previous_filename of a renamed file, deduplicated', () => {
  expect(
    changedPaths([
      { filename: 'apps/web/new.ts', previous_filename: 'scripts/old.ts' },
      { filename: 'scripts/old.ts', previous_filename: null },
      { filename: 'README.md' },
    ]),
  ).toEqual(['apps/web/new.ts', 'scripts/old.ts', 'README.md']);

  const policy = {
    mode: 'enforce',
    rules: [{ name: 'harness', paths: ['scripts/'], require: ['human'] }],
  };
  expect(
    requirementsFor(policy, changedPaths([{ filename: 'apps/web/new.ts', previous_filename: 'scripts/old.ts' }])),
  ).toEqual([{ requirement: 'human', rule: 'harness', files: ['scripts/old.ts'] }]);
});

test('AC-3: sameHead requires both strings to have at least 7 characters', () => {
  expect(sameHead('abc123', HEAD)).toBe(false);
  expect(sameHead(HEAD, 'abc123')).toBe(false);
  expect(sameHead('', HEAD)).toBe(false);
  expect(sameHead(HEAD, '')).toBe(false);
  expect(sameHead('abc1234', HEAD)).toBe(true);
  expect(sameHead(HEAD, 'abc1234')).toBe(true);
});

test('AC-3: policyBlockers enforces human flag, formats up to first 3 files, and uses the real PR number', () => {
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
  expect(policyBlockers(pr({ number: 324 }), reqs, { human: false })).toEqual([
    'harness changes scripts/a.mjs, scripts/b.mjs, scripts/c.mjs need the owner: the owner merges with node scripts/merge.mjs 324 --human',
  ]);
  expect(policyBlockers(pr(), reqs, { human: false, number: 99 })).toEqual([
    'harness changes scripts/a.mjs, scripts/b.mjs, scripts/c.mjs need the owner: the owner merges with node scripts/merge.mjs 99 --human',
  ]);
  expect(policyBlockers(pr(), reqs, { human: true })).toEqual([]);
});

test('AC-3: policyBlockers enforces trusted rule-review markers and rule-review-accepted after 2 rounds', () => {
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

  const reviewAccepted = { authorAssociation: 'MEMBER', body: `<!-- review-accepted head=${sha7} -->` };
  const ruleReviewAccepted = { authorAssociation: 'MEMBER', body: `<!-- rule-review-accepted head=${sha7} -->` };
  const round1 = rr('1111111aaaa', 0, 1);
  const round2 = rr(HEAD, 0, 1);

  expect(policyBlockers(pr({ comments: [reviewAccepted] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [round1, round2, reviewAccepted] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [round1, ruleReviewAccepted] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [round2, ruleReviewAccepted] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [rr(HEAD, 0, 1), rr(HEAD, 0, 1), ruleReviewAccepted] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [rr('1111111aaaa', 0, 1, 'NONE'), round2, ruleReviewAccepted] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [round1, round2, { authorAssociation: 'NONE', body: ruleReviewAccepted.body }] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [round1, round2, { authorAssociation: 'OWNER', body: '<!-- rule-review-accepted head=0000000 -->' }] }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: [round1, round2, ruleReviewAccepted] }), reqs)).toEqual([]);
});

test('AC-3: an accept posted before a newer failing rule-review marker does not pass', () => {
  const reqs = [{ requirement: 'rule-review', rule: 'finance', files: ['apps/api/src/modules/finance/x.ts'] }];
  const sha7 = HEAD.slice(0, 7);
  const expected = `finance changes need a clean rule-review marker for head ${sha7}; run skill rule-review`;
  const rr = (head = HEAD, high = 0, medium = 0, authorAssociation = 'OWNER') => ({
    authorAssociation,
    body: `<!-- rule-review head=${head} high=${high} medium=${medium} -->`,
  });
  const ruleReviewAccepted = (head = HEAD, authorAssociation = 'MEMBER') => ({
    authorAssociation,
    body: `<!-- rule-review-accepted head=${head} -->`,
  });
  const old = '1111111aaaa';

  const comments = [rr(old, 0, 1), rr(HEAD, 0, 1), ruleReviewAccepted(HEAD), rr(HEAD, 1, 0)];
  expect(policyBlockers(pr({ comments }), reqs)).toEqual([expected]);
  expect(policyBlockers(pr({ comments: comments.slice(0, -1) }), reqs)).toEqual([]);

  const sameBodyBefore = {
    authorAssociation: 'OWNER',
    body: `${ruleReviewAccepted(HEAD).body}\n${rr(HEAD, 1, 0).body}`,
  };
  expect(policyBlockers(pr({ comments: [rr(old, 0, 1), sameBodyBefore] }), reqs)).toEqual([expected]);

  const sameBodyAfter = {
    authorAssociation: 'OWNER',
    body: `${rr(HEAD, 1, 0).body}\n${ruleReviewAccepted(HEAD).body}`,
  };
  expect(policyBlockers(pr({ comments: [rr(old, 0, 1), sameBodyAfter] }), reqs)).toEqual([]);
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
