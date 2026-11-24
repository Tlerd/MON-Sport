// Proves the pure steward decision rules of scripts/steward-rules.mjs without GitHub, git, or an agent.

import { expect, test } from 'vitest';
import {
  attemptsLeft,
  gate,
  handledCommandIds,
  MARKER,
  newLines,
  nextTask,
  parseCommand,
  pendingCommand,
  protectedConflicts,
  resolvedPaths,
  reviewFindings,
  undoText,
} from '../scripts/steward-rules.mjs';

const HEAD = 'a1b2c3d'.padEnd(40, '0');
const OTHER_HEAD = 'f9e8d7c'.padEnd(40, '0');
const AUTHORS = ['Tlerd'];

const run = (conclusion, status = 'COMPLETED', id = '101') => ({
  __typename: 'CheckRun',
  name: 'check',
  status,
  conclusion,
  detailsUrl: `https://github.com/Tlerd/MON-Sport/actions/runs/${id}/job/9${id}`,
});

const pr = (number, rollup, more = {}) => ({
  number,
  headRefName: `feat/${number}-x`,
  headRefOid: HEAD,
  isCrossRepository: false,
  author: { login: 'Tlerd' },
  mergeable: 'MERGEABLE',
  statusCheckRollup: rollup,
  ...more,
});

const comment = (id, body, more = {}) => ({
  id,
  author: { login: 'Tlerd' },
  authorAssociation: 'OWNER',
  body,
  createdAt: '2026-01-01T00:00:00Z',
  ...more,
});

test('AC-1: nextTask skips a fork, an author not allowed, and head main', () => {
  const red = [run('FAILURE')];
  expect(nextTask(pr(6, red, { isCrossRepository: true }), [], AUTHORS)).toEqual({
    action: 'skip',
    reason: 'comes from a fork',
  });
  expect(nextTask(pr(7, red, { author: { login: 'someone' } }), [], AUTHORS)).toEqual({
    action: 'skip',
    reason: 'author someone is not allowed',
  });
  expect(nextTask(pr(8, red, { headRefName: 'main' }), [], AUTHORS)).toEqual({
    action: 'skip',
    reason: 'head branch is main',
  });
  expect(gate(pr(9, red), AUTHORS)).toBeNull();
});

test('AC-2: nextTask picks stop before command before conflict before ci before review, and skip when idle', () => {
  const stop = comment('c-stop', '@agy stop', { createdAt: '2026-01-01T00:02:00Z' });
  const cmd = comment('c-cmd', '@agy fix typo', { createdAt: '2026-01-01T00:01:00Z' });
  const review = comment('c-rev', `Fix bug\n<!-- review head=${HEAD} high=1 medium=0 -->`);
  const red = [run('FAILURE')];
  const green = [run('SUCCESS')];

  const fullPr = pr(10, red, { mergeable: 'CONFLICTING' });
  expect(nextTask(fullPr, [review, cmd, stop], AUTHORS).action).toBe('stop');
  expect(nextTask(fullPr, [review, cmd], AUTHORS).action).toBe('command');
  expect(nextTask(fullPr, [review], AUTHORS).action).toBe('conflict');
  expect(nextTask(pr(10, red), [review], AUTHORS).action).toBe('ci');
  expect(nextTask(pr(10, green), [review], AUTHORS).action).toBe('review');
  expect(nextTask(pr(10, green), [], AUTHORS)).toEqual({ action: 'skip', reason: 'nothing to do' });
  expect(nextTask(pr(10, [run(null, 'IN_PROGRESS')]), [review], AUTHORS).action).toBe('review');
});

test('AC-3: parseCommand recognizes stop variants and nextTask returns stop with comment id', () => {
  expect(parseCommand('@agy stop')).toEqual({ kind: 'stop' });
  expect(parseCommand('@AGY stop.')).toEqual({ kind: 'stop' });
  expect(parseCommand('  @agy STOP!  ')).toEqual({ kind: 'stop' });

  const c1 = comment('IC_stop1', '@agy stop', { createdAt: '2026-01-01T00:01:00Z' });
  const c2 = comment('IC_run1', '@agy fix typo', { createdAt: '2026-01-01T00:00:00Z' });
  const task = nextTask(pr(11, [run('SUCCESS')]), [c2, c1], AUTHORS);
  expect(task.action).toBe('stop');
  expect(task.command?.id).toBe('IC_stop1');
});

test('AC-4: parseCommand and pendingCommand handle run instructions, non-commands, unauthorized authors, handled markers, and ordering', () => {
  expect(parseCommand('@agy fix the typo in X')).toEqual({ kind: 'run', text: 'fix the typo in X' });
  expect(parseCommand('@agy\nline one\nline two')).toEqual({ kind: 'run', text: 'line one\nline two' });
  expect(parseCommand('please @agy do x')).toBeNull();
  expect(parseCommand(`${MARKER} cmd=1 -->`)).toBeNull();
  expect(parseCommand('@agy')).toBeNull();
  expect(parseCommand('@agy   ')).toBeNull();
  expect(parseCommand('@agymore do x')).toBeNull();

  const intruder = comment('c-intruder', '@agy do bad', { author: { login: 'stranger' } });
  const handledRun = comment('c-done', '@agy done', { createdAt: '2026-01-01T00:00:00Z' });
  const handledStop = comment('c-stop-done', '@agy stop', { createdAt: '2026-01-01T00:00:30Z' });
  const markerRun = comment('m1', `${MARKER} cmd=c-done -->\nDone.`);
  const markerStop = comment('m2', `${MARKER}:stop cmd=c-stop-done -->\nStopped.`);
  const newerRun = comment('c-new', '@agy second task', { createdAt: '2026-01-01T00:03:00Z' });
  const olderRun = comment('c-old', '@agy first task', { createdAt: '2026-01-01T00:02:00Z' });

  const comments = [intruder, handledRun, handledStop, markerRun, markerStop, newerRun, olderRun];
  expect(handledCommandIds(comments)).toEqual(new Set(['c-done', 'c-stop-done']));
  expect(pendingCommand(comments, AUTHORS)).toEqual({ id: 'c-old', kind: 'run', text: 'first task' });
});

test('AC-5: a PR with mergeable CONFLICTING gives action conflict even while CI is red', () => {
  const task = nextTask(pr(12, [run('FAILURE')], { mergeable: 'CONFLICTING' }), [], AUTHORS);
  expect(task.action).toBe('conflict');
});

test('AC-6: protectedConflicts, resolvedPaths, and newLines filter conflict paths and diff lines', () => {
  expect(protectedConflicts(['apps/a.ts', '.github/workflows/ci.yml'])).toEqual(['.github/workflows/ci.yml']);
  expect(protectedConflicts(['scripts/x.mjs', 'harness/y.test.mjs', 'AGENTS.md'])).toEqual([
    'scripts/x.mjs',
    'harness/y.test.mjs',
    'AGENTS.md',
  ]);

  expect(resolvedPaths(['a.ts', 'b.ts', 'c.ts'], ['c.ts', 'd.ts', 'a.ts'])).toEqual(['a.ts', 'c.ts']);
  expect(newLines(['+one', '+two', '+three'], ['+three', '+four', '+one'])).toEqual(['+one', '+three']);
});

test('AC-7: reviewFindings returns latest trusted marker body for current head when high + medium > 0', () => {
  const shortHead = HEAD.slice(0, 7);
  const oldBad = comment('r1', `Old bad\n<!-- review head=${shortHead} high=1 medium=1 -->`, {
    createdAt: '2026-01-01T00:01:00Z',
  });
  const untrusted = comment('r2', `Fake\n<!-- review head=${HEAD} high=2 medium=0 -->`, {
    authorAssociation: 'NONE',
    createdAt: '2026-01-01T00:02:00Z',
  });
  const otherHead = comment('r3', `Other\n<!-- review head=${OTHER_HEAD} high=3 medium=0 -->`, {
    createdAt: '2026-01-01T00:03:00Z',
  });
  const memberBad = comment('r4', `Member review\n<!-- review head=${HEAD} high=0 medium=2 -->`, {
    authorAssociation: 'MEMBER',
    createdAt: '2026-01-01T00:04:00Z',
  });
  const collabZero = comment('r5', `Clean now\n<!-- review head=${shortHead} high=0 medium=0 -->`, {
    authorAssociation: 'COLLABORATOR',
    createdAt: '2026-01-01T00:05:00Z',
  });

  expect(reviewFindings([untrusted], HEAD)).toBeNull();
  expect(reviewFindings([otherHead], HEAD)).toBeNull();
  expect(reviewFindings([oldBad, untrusted, otherHead], HEAD)).toBe(oldBad.body);
  expect(reviewFindings([oldBad, memberBad], shortHead)).toBe(memberBad.body);
  expect(reviewFindings([oldBad, memberBad, collabZero], HEAD)).toBeNull();
  expect(reviewFindings([oldBad], HEAD.slice(0, 6))).toBeNull();
});

test('AC-8: attemptsLeft tracks each kind independently and skips cmd markers', () => {
  const ciOld = comment('a1', `${MARKER} attempt 1 -->`);
  const conflict1 = comment('a2', `${MARKER} attempt 1 kind=conflict -->`);
  const review1 = comment('a3', `${MARKER} attempt 1 kind=review -->`);
  const review2 = comment('a4', `${MARKER} attempt 2 kind=review -->`);
  const giveUpReview = comment('a5', `${MARKER}:give-up kind=review -->`);
  const giveUpOld = comment('a6', `${MARKER}:give-up -->`);
  const cmdMarker = comment('a7', `${MARKER} cmd=c1 -->`);
  const stopMarker = comment('a8', `${MARKER}:stop cmd=c2 -->`);

  expect(attemptsLeft([ciOld, conflict1, review1, cmdMarker, stopMarker])).toBe(1);
  expect(attemptsLeft([ciOld, conflict1, review1, cmdMarker, stopMarker], 'conflict')).toBe(1);
  expect(attemptsLeft([ciOld, conflict1, review1, review2, cmdMarker, stopMarker], 'review')).toBe(0);
  expect(attemptsLeft([ciOld, conflict1, review1, review2, giveUpReview], 'review')).toBe(2);
  expect(attemptsLeft([ciOld, conflict1, review1, review2, giveUpReview], 'conflict')).toBe(1);
  expect(attemptsLeft([ciOld, conflict1, review1, giveUpOld], 'ci')).toBe(2);
  expect(attemptsLeft([ciOld, conflict1, review1, giveUpOld], 'conflict')).toBe(1);
});

test('AC-9: undoText returns normal or merge revert command', () => {
  expect(undoText('abc1234', false)).toContain('git revert abc1234');
  expect(undoText('abc1234', false)).not.toContain('-m 1');
  expect(undoText('abc1234', true)).toContain('git revert -m 1 abc1234');
});
