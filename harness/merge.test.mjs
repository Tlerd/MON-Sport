// Proves the decisions of scripts/merge.mjs: the one way to merge a pull request.

import { expect, test } from 'vitest';
import { changedPaths, ciState, deleteBranchArgs, evaluateMerge, latestChecks, mergeArgs, mergeBlockers, mergeResult, readPolicyResponse, reviewMarker } from '../scripts/merge.mjs';

const HEAD = 'abc1234def5678abc1234def5678abc1234def56';
const green = [{ __typename: 'CheckRun', status: 'COMPLETED', conclusion: 'SUCCESS' }];
const marker = (head = HEAD, high = 0, medium = 0, authorAssociation = 'OWNER') => ({ authorAssociation, body: `Review.\n<!-- review head=${head} high=${high} medium=${medium} -->` });
const pr = (more = {}) => ({ state: 'OPEN', isDraft: false, baseRefName: 'main', headRefName: 'feat/1-1-x', headRefOid: HEAD, statusCheckRollup: green, comments: [marker()], ...more });

test('a green open pull request with a clean marker for its head has no blocker', () => {
  expect(mergeBlockers(pr())).toEqual([]);
});

test('a stacked pull request whose base is not main blocks, and names the base to merge first', () => {
  const blockers = mergeBlockers(pr({ baseRefName: 'feat/1-1-x', headRefName: 'feat/1-2-y' }));
  expect(blockers).toHaveLength(1);
  expect(blockers[0]).toContain('feat/1-1-x');
  expect(mergeBlockers(pr({ baseRefName: undefined }))).toHaveLength(1);
});

test('a red or pending check blocks', () => {
  const red = [{ __typename: 'CheckRun', status: 'COMPLETED', conclusion: 'FAILURE' }];
  const pending = [{ __typename: 'CheckRun', status: 'IN_PROGRESS', conclusion: null }];
  expect(mergeBlockers(pr({ statusCheckRollup: red }))).toHaveLength(1);
  expect(mergeBlockers(pr({ statusCheckRollup: pending }))).toHaveLength(1);
  expect(mergeBlockers(pr({ statusCheckRollup: [] }))).toHaveLength(1);
});

test('no marker, a marker for an older head, or open findings block', () => {
  expect(mergeBlockers(pr({ comments: [] }))).toHaveLength(1);
  expect(mergeBlockers(pr({ comments: [marker('0000000aaaa')] }))).toHaveLength(1);
  expect(mergeBlockers(pr({ comments: [marker(HEAD, 0, 1)] }))).toHaveLength(1);
  expect(mergeBlockers(pr({ comments: [marker(HEAD, 1, 0)] }))).toHaveLength(1);
});

test('the latest marker of the current head decides', () => {
  expect(mergeBlockers(pr({ comments: [marker(HEAD, 0, 2), marker(HEAD, 0, 0)] }))).toEqual([]);
  expect(mergeBlockers(pr({ comments: [marker(HEAD, 0, 0), marker(HEAD, 0, 2)] }))).toHaveLength(1);
});

test('a short head in the marker matches the full head', () => {
  expect(mergeBlockers(pr({ comments: [marker(HEAD.slice(0, 7))] }))).toEqual([]);
});

test('a closed, draft, or main pull request blocks', () => {
  expect(mergeBlockers(pr({ state: 'MERGED' }))).toHaveLength(1);
  expect(mergeBlockers(pr({ isDraft: true }))).toHaveLength(1);
  expect(mergeBlockers(pr({ headRefName: 'main' }))).toHaveLength(1);
});

// AGENTS.md "Autonomy": after 2 review rounds an open finding is recorded and the work continues.
test('an accepted marker lets an open finding pass only after 2 review rounds', () => {
  const accepted = { authorAssociation: 'OWNER', body: `<!-- review-accepted head=${HEAD.slice(0, 7)} -->` };
  const round1 = marker('1111111111', 0, 1);
  const round2 = marker(HEAD, 0, 1);
  expect(mergeBlockers(pr({ comments: [round2, accepted] }))).toHaveLength(1);
  expect(mergeBlockers(pr({ comments: [round1, round2, accepted] }))).toEqual([]);
  expect(mergeBlockers(pr({ comments: [round1, round2, { authorAssociation: 'OWNER', body: '<!-- review-accepted head=0000000 -->' }] }))).toHaveLength(1);
});

test('a marker or an accepted marker from an outside commenter is ignored', () => {
  expect(mergeBlockers(pr({ comments: [marker(HEAD, 0, 0, 'NONE')] }))).toHaveLength(1);
  expect(mergeBlockers(pr({ comments: [marker(HEAD, 1, 0), marker(HEAD, 0, 0, 'CONTRIBUTOR')] }))).toHaveLength(1);
  expect(mergeBlockers(pr({ comments: [marker(HEAD, 0, 0, 'COLLABORATOR')] }))).toEqual([]);
  const outsideAccept = { authorAssociation: 'NONE', body: `<!-- review-accepted head=${HEAD.slice(0, 7)} -->` };
  expect(mergeBlockers(pr({ comments: [marker('1111111111', 0, 1), marker(HEAD, 0, 1), outsideAccept] }))).toHaveLength(1);
});

test('a pull request from a fork blocks', () => {
  expect(mergeBlockers(pr({ isCrossRepository: true }))).toHaveLength(1);
});

test('two markers for one head are one round, so a retried comment does not accept a finding', () => {
  const accepted = { authorAssociation: 'OWNER', body: `<!-- review-accepted head=${HEAD.slice(0, 7)} -->` };
  expect(mergeBlockers(pr({ comments: [marker(HEAD, 0, 1), marker(HEAD, 0, 1), accepted] }))).toHaveLength(1);
});

test('only the newest run of a check counts, so an old red run of an edited check does not block', () => {
  const run = (conclusion, time) => ({ __typename: 'CheckRun', workflowName: 'pr-gates', name: 'gates', status: 'COMPLETED', conclusion, startedAt: time, completedAt: time });
  const old = run('FAILURE', '2026-10-22T01:00:00Z');
  const fresh = run('SUCCESS', '2026-10-22T02:00:00Z');
  expect(latestChecks([old, fresh])).toEqual([fresh]);
  // The order of the rollup does not decide: the time does.
  expect(latestChecks([fresh, old])).toEqual([fresh]);
  expect(mergeBlockers(pr({ statusCheckRollup: [fresh, old] }))).toEqual([]);
  expect(mergeBlockers(pr({ statusCheckRollup: [run('SUCCESS', '2026-10-22T01:00:00Z'), run('FAILURE', '2026-10-22T02:00:00Z')] }))).toHaveLength(1);
});

// A queued rerun has no usable start time. It must not lose to the old green run of the same check.
test('a queued or running rerun of a check blocks, whatever its time and its place in the rollup', () => {
  const done = { __typename: 'CheckRun', workflowName: 'pr-gates', name: 'gates', status: 'COMPLETED', conclusion: 'SUCCESS', startedAt: '2026-10-22T02:00:00Z', completedAt: '2026-10-22T02:01:00Z' };
  for (const startedAt of [null, '', '0001-01-01T00:00:00Z', '2026-10-22T01:00:00Z']) {
    const queued = { __typename: 'CheckRun', workflowName: 'pr-gates', name: 'gates', status: 'QUEUED', conclusion: null, startedAt };
    expect(mergeBlockers(pr({ statusCheckRollup: [done, queued] }))).toHaveLength(1);
    expect(mergeBlockers(pr({ statusCheckRollup: [queued, done] }))).toHaveLength(1);
  }
});

// --delete-branch also switches the local checkout to main. That fails when another worktree holds main,
// after the merge on GitHub already happened (2026-11-12, PR 227 and 228). The branch is deleted on the remote only.
test('the merge command pins the head that was checked and never touches the local checkout', () => {
  expect(mergeArgs('95', pr())).toEqual(['pr', 'merge', '95', '--merge', '--match-head-commit', HEAD]);
});

test('the remote head branch is deleted through the GitHub API, as gh did, and a fork branch is left alone', () => {
  expect(deleteBranchArgs(pr())).toEqual(['api', '-X', 'DELETE', 'repos/{owner}/{repo}/git/refs/heads/feat/1-1-x']);
  expect(deleteBranchArgs(pr({ isCrossRepository: true }))).toBeNull();
  // An unencoded "#" would end the URL at "feat/a" and delete that branch instead.
  expect(deleteBranchArgs(pr({ headRefName: 'feat/a#b%c' }))).toEqual(['api', '-X', 'DELETE', 'repos/{owner}/{repo}/git/refs/heads/feat/a%23b%25c']);
});

test('the state on GitHub after the merge decides the result, not the exit code of gh', () => {
  expect(mergeResult({ status: 0, state: 'MERGED' })).toEqual({ merged: true, unknown: false, warning: null });
  // gh merged on GitHub, then failed on a local step.
  const late = mergeResult({ status: 1, state: 'MERGED', stderr: "fatal: 'main' is already used by worktree" });
  expect(late.merged).toBe(true);
  expect(late.warning).toContain('already used by worktree');
  expect(mergeResult({ status: 1, state: 'OPEN', stderr: 'boom' })).toEqual({ merged: false, unknown: false, warning: null });
  // gh said yes, but GitHub did not merge (for example, the head moved).
  expect(mergeResult({ status: 0, state: 'OPEN' })).toEqual({ merged: false, unknown: false, warning: null });
});

test('a state that could not be read is unknown, never reported as not merged', () => {
  for (const state of ['', undefined, null]) {
    expect(mergeResult({ status: 0, state })).toEqual({ merged: false, unknown: true, warning: null });
  }
});

test('reviewMarker reads the numbers and ignores text that is not a marker', () => {
  expect(reviewMarker('<!-- review head=abc1234 high=0 medium=2 -->')).toEqual({ head: 'abc1234', high: 0, medium: 2 });
  expect(reviewMarker('review head=abc1234 high=0 medium=0')).toBeNull();
});

test('AC-1: readPolicyResponse fails closed on empty text and non-404 errors, and treats HTTP 404 as missing', () => {
  expect(readPolicyResponse({ status: 0, stdout: '' }, 'main')).toEqual({
    policy: null,
    blocker: 'the approval policy on main is invalid: the file is empty',
  });
  expect(readPolicyResponse({ status: 0, stdout: '   \n\t ' }, 'main')).toEqual({
    policy: null,
    blocker: 'the approval policy on main is invalid: the file is empty',
  });
  expect(readPolicyResponse({ status: 1, stderr: 'HTTP 502 Bad Gateway (request id 94041)' }, 'main')).toEqual({
    policy: null,
    blocker: 'the approval policy could not be read: HTTP 502 Bad Gateway (request id 94041)',
  });
  expect(readPolicyResponse({ status: 1, stderr: 'Not Found' }, 'main')).toEqual({
    policy: null,
    blocker: 'the approval policy could not be read: Not Found',
  });
  expect(readPolicyResponse({ status: 1, stderr: 'HTTP 404: Not Found' }, 'main')).toEqual({
    policy: null,
    blocker: null,
  });
});

test('AC-1: missing policy (HTTP 404) adds no blocker; unreadable or invalid policy fails closed', () => {
  const samplePr = pr();
  const files = [{ filename: 'scripts/merge.mjs' }];

  expect(evaluateMerge(samplePr, { status: 1, stderr: 'gh: Not Found (HTTP 404)' }, files)).toEqual({ blockers: [], observed: [] });
  expect(evaluateMerge(samplePr, { status: 1, stderr: 'HTTP 404: Not Found' }, files)).toEqual({ blockers: [], observed: [] });

  const unreadable = evaluateMerge(samplePr, { status: 1, stderr: 'HTTP 502 Bad Gateway (request id 94041)\nretry later' }, files);
  expect(unreadable.blockers).toEqual(['the approval policy could not be read: HTTP 502 Bad Gateway (request id 94041)']);
  expect(unreadable.observed).toEqual([]);

  const empty = evaluateMerge(samplePr, { status: 0, stdout: '   ' }, files);
  expect(empty.blockers).toEqual(['the approval policy on main is invalid: the file is empty']);

  const invalid = evaluateMerge(samplePr, { status: 0, stdout: JSON.stringify({ mode: 'bad', rules: 'nope' }) }, files);
  expect(invalid.blockers).toHaveLength(1);
  expect(invalid.blockers[0]).toContain('the approval policy on main is invalid:');
  expect(invalid.blockers[0]).toContain('; ');
});

test('AC-2: changedPaths returns both names of a renamed file and evaluateMerge fails closed on incomplete or failed file lists', () => {
  expect(changedPaths([{ filename: 'apps/web/new.ts', previous_filename: 'scripts/old.ts' }])).toEqual([
    'apps/web/new.ts',
    'scripts/old.ts',
  ]);

  const enforcePolicy = JSON.stringify({
    mode: 'enforce',
    rules: [{ name: 'harness', paths: ['scripts/'], require: ['human'] }],
  });
  const observePolicy = JSON.stringify({
    mode: 'observe',
    rules: [{ name: 'harness', paths: ['scripts/'], require: ['human'] }],
  });

  const renamed = evaluateMerge(
    pr({ number: 324, changedFiles: 1 }),
    { status: 0, stdout: enforcePolicy },
    [{ filename: 'apps/web/new.ts', previous_filename: 'scripts/old.ts' }],
  );
  expect(renamed.blockers).toEqual([
    'harness changes scripts/old.ts need the owner: the owner merges with node scripts/merge.mjs 324 --human',
  ]);

  const paged = evaluateMerge(
    pr({ number: 324, changedFiles: 2 }),
    { status: 0, stdout: enforcePolicy },
    { status: 0, stdout: JSON.stringify([[{ filename: 'scripts/a.mjs' }], [{ filename: 'README.md' }]]) },
  );
  expect(paged.blockers).toEqual([
    'harness changes scripts/a.mjs need the owner: the owner merges with node scripts/merge.mjs 324 --human',
  ]);

  const incomplete = evaluateMerge(
    pr({ changedFiles: 3 }),
    { status: 0, stdout: observePolicy },
    [{ filename: 'README.md' }, { filename: 'docs/x.md' }],
  );
  expect(incomplete.blockers).toEqual(['the file list of the pull request is incomplete: 2 of 3']);

  const failedFilesApi = evaluateMerge(
    pr({ changedFiles: 1 }),
    { status: 0, stdout: observePolicy },
    { status: 1, stderr: 'HTTP 502 Bad Gateway\nretry' },
  );
  expect(failedFilesApi.blockers).toEqual(['the file list of the pull request could not be read: HTTP 502 Bad Gateway']);
});

test('AC-4: observe mode reports policy blockers in observed while enforce mode blocks without --human or rule-review', () => {
  const observePolicy = JSON.stringify({
    mode: 'observe',
    rules: [{ name: 'harness', paths: ['scripts/'], require: ['human'] }],
  });
  const enforcePolicy = JSON.stringify({
    mode: 'enforce',
    rules: [{ name: 'harness', paths: ['scripts/'], require: ['human'] }],
  });
  const samplePr = pr({ number: 324 });
  const files = [{ filename: 'scripts/merge.mjs' }];

  const obs = evaluateMerge(samplePr, { status: 0, stdout: observePolicy }, files);
  expect(obs.blockers).toEqual([]);
  expect(obs.observed).toEqual([
    'harness changes scripts/merge.mjs need the owner: the owner merges with node scripts/merge.mjs 324 --human',
  ]);

  const enfBlocked = evaluateMerge(samplePr, { status: 0, stdout: enforcePolicy }, files, { human: false });
  expect(enfBlocked.blockers).toEqual([
    'harness changes scripts/merge.mjs need the owner: the owner merges with node scripts/merge.mjs 324 --human',
  ]);
  expect(enfBlocked.observed).toEqual([]);

  const enfHuman = evaluateMerge(samplePr, { status: 0, stdout: enforcePolicy }, files, { human: true });
  expect(enfHuman).toEqual({ blockers: [], observed: [] });
});

test('CI is red when one check failed, even while another still runs', () => {
  const run = (conclusion, status = 'COMPLETED') => ({ __typename: 'CheckRun', status, conclusion });
  expect(ciState([run('SUCCESS'), run('FAILURE')])).toBe('red');
  expect(ciState([run('FAILURE'), run(null, 'IN_PROGRESS')])).toBe('red');
  expect(ciState([run('TIMED_OUT')])).toBe('red');
  expect(ciState([{ __typename: 'StatusContext', state: 'ERROR' }])).toBe('red');
});

test('CI is pending, green, or none when no check failed', () => {
  const run = (conclusion, status = 'COMPLETED') => ({ __typename: 'CheckRun', status, conclusion });
  expect(ciState([run('SUCCESS'), run(null, 'QUEUED')])).toBe('pending');
  expect(ciState([run('SUCCESS'), run('SKIPPED'), run('NEUTRAL')])).toBe('green');
  expect(ciState([])).toBe('none');
  expect(ciState(undefined)).toBe('none');
});
