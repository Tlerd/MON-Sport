// Pure decision rules for scripts/ci-autofix.mjs (no filesystem or process calls).

export const LABEL = 'agent-autofix';
export const MARKER = '<!-- agent-autofix';
export const MAX_ATTEMPTS = 2;

export const FAILED = new Set(['FAILURE', 'TIMED_OUT', 'CANCELLED', 'ACTION_REQUIRED', 'STARTUP_FAILURE', 'ERROR']);
export const PASSED = new Set(['SUCCESS', 'SKIPPED', 'NEUTRAL']);

// A fix that edits these could switch a check off instead of fixing the code.
export const PROTECTED = [
  /^\.github\//,
  /^\.githooks\//,
  /^\.claude\//,
  /^\.agents\//,
  /^\.gemini\//,
  /^scripts\//,
  /^harness\//,
  /^AGENTS\.md$/,
  /^\.dependency-cruiser\.cjs$/,
  /(^|\/)vitest\.config\.[cm]?[jt]s$/,
];
export const CHEATS = [/\b(it|test|describe)\.(skip|only|todo)\b/, /@ts-(ignore|nocheck|expect-error)/, /eslint-disable/];

const TRUSTED = new Set(['OWNER', 'MEMBER', 'COLLABORATOR']);
const REVIEW_MARKER = /<!--\s*review\s+head=([0-9a-f]{7,40})\s+high=(\d+)\s+medium=(\d+)\s*-->/g;

const sameHead = (a, b) => Boolean(a && b && a.length >= 7 && b.length >= 7 && (a.startsWith(b) || b.startsWith(a)));

const byCreatedAt = (a, b) => {
  const ta = a.createdAt ? Date.parse(a.createdAt) : 0;
  const tb = b.createdAt ? Date.parse(b.createdAt) : 0;
  return (Number.isNaN(ta) ? 0 : ta) - (Number.isNaN(tb) ? 0 : tb);
};

/** 'red' when a check failed, 'pending' while one runs, 'green' when all passed, 'none' without checks. */
export function ciState(rollup = []) {
  if (!rollup?.length) return 'none';
  const results = rollup.map((c) => (c.__typename === 'StatusContext' ? c.state : c.status === 'COMPLETED' ? c.conclusion : 'PENDING'));
  if (results.some((r) => FAILED.has(r))) return 'red';
  if (results.every((r) => PASSED.has(r))) return 'green';
  return 'pending';
}

// The description gate fails for a reason that code cannot fix: the fix is an edit of the pull request description.
export const codeChecks = (rollup = []) => rollup.filter((c) => c.workflowName !== 'pr-gates');

export function failedRunIds(rollup = []) {
  const ids = codeChecks(rollup)
    .filter((c) => c.__typename === 'CheckRun' && FAILED.has(c.conclusion))
    .map((c) => /\/actions\/runs\/(\d+)/.exec(c.detailsUrl ?? '')?.[1])
    .filter(Boolean);
  return [...new Set(ids)];
}

/** files: [status, path] from `git diff --name-status`. added: the "+" lines of `git diff -U0`. */
export function diffProblems(files, added) {
  const problems = [];
  for (const [status, path] of files) {
    if (PROTECTED.some((p) => p.test(path))) problems.push(`edits a protected path: ${path}`);
    else if (status.startsWith('D') && /\.test\.[cm]?[jt]sx?$/.test(path)) problems.push(`deletes a test: ${path}`);
  }
  for (const line of added) {
    if (CHEATS.some((p) => p.test(line))) problems.push(`switches a check off: ${line.slice(1).trim()}`);
  }
  return problems;
}

/** Parses an `@agy` command from a PR comment body, or returns null. */
export function parseCommand(body = '') {
  const match = /^@agy\b\s*(.*)$/is.exec((body ?? '').trim());
  if (!match) return null;
  const rest = match[1].trim();
  if (!rest) return null;
  if (/^stop[.!]?$/i.test(rest)) return { kind: 'stop' };
  return { kind: 'run', text: rest };
}

/** Comment ids already handled via `cmd=<id>` inside a steward marker comment. */
export function handledCommandIds(comments = []) {
  const ids = new Set();
  for (const { body = '' } of comments) {
    if (!body.includes(MARKER)) continue;
    for (const match of body.matchAll(/\bcmd=([^\s>]+)/g)) ids.add(match[1]);
  }
  return ids;
}

/** Picks the next unhandled `@agy` command from allowed authors: latest stop wins, else oldest run. */
export function pendingCommand(comments = [], authors = []) {
  const allowed = new Set(authors);
  const handled = handledCommandIds(comments);
  const ordered = [...comments].sort(byCreatedAt);
  const runs = [];
  let latestStop = null;
  for (const c of ordered) {
    if (!allowed.has(c.author?.login) || handled.has(c.id)) continue;
    const cmd = parseCommand(c.body);
    if (!cmd) continue;
    if (cmd.kind === 'stop') latestStop = { id: c.id, kind: 'stop' };
    else runs.push({ id: c.id, kind: 'run', text: cmd.text });
  }
  return latestStop ?? runs[0] ?? null;
}

/** Body of the latest trusted Reviewer marker for the current head when high + medium > 0, else null. */
export function reviewFindings(comments = [], headSha = '') {
  if (!headSha || headSha.length < 7) return null;
  const ordered = [...comments].sort(byCreatedAt);
  let latest = null;
  for (const c of ordered) {
    if (!TRUSTED.has(c.authorAssociation)) continue;
    const marker = [...(c.body ?? '').matchAll(REVIEW_MARKER)].at(-1);
    if (!marker || !sameHead(headSha, marker[1])) continue;
    latest = { body: c.body, high: Number(marker[2]), medium: Number(marker[3]) };
  }
  if (!latest || latest.high + latest.medium === 0) return null;
  return latest.body;
}

/** Attempts left in the current round for a task kind. A give-up comment resets that kind only. */
export function attemptsLeft(comments = [], kind = 'ci') {
  let used = 0;
  for (const { body = '' } of comments) {
    if (!body.includes(MARKER) || body.includes('cmd=') || body.includes(`${MARKER}:stop`)) continue;
    const markerKind = /\bkind=([a-z]+)/.exec(body)?.[1] ?? 'ci';
    if (markerKind !== kind) continue;
    if (body.includes(`${MARKER}:give-up`)) used = 0;
    else used += 1;
  }
  return Math.max(0, MAX_ATTEMPTS - used);
}

/** Gate reason when a PR cannot be touched by the steward, else null. */
export function gate(pr, authors) {
  if (pr.isCrossRepository) return 'comes from a fork';
  if (!authors.includes(pr.author?.login)) return `author ${pr.author?.login} is not allowed`;
  if (pr.headRefName === 'main') return 'head branch is main';
  return null;
}

/** Picks the single next action for a PR: stop > command > conflict > ci > review > skip. */
export function nextTask(pr, comments = [], authors = []) {
  const blocked = gate(pr, authors);
  if (blocked) return { action: 'skip', reason: blocked };

  const command = pendingCommand(comments, authors);
  if (command?.kind === 'stop') return { action: 'stop', reason: `stop requested in ${command.id}`, command };
  if (command?.kind === 'run') return { action: 'command', reason: `command requested in ${command.id}`, command };

  if (pr.mergeable === 'CONFLICTING') return { action: 'conflict', reason: 'has a merge conflict' };

  const state = ciState(codeChecks(pr.statusCheckRollup));
  if (state === 'red') return { action: 'ci', reason: 'CI is red' };

  const findings = reviewFindings(comments, pr.headRefOid);
  if (findings) return { action: 'review', reason: 'Reviewer left open findings', findings };

  return { action: 'skip', reason: 'nothing to do' };
}

export const protectedConflicts = (paths = []) => paths.filter((path) => PROTECTED.some((p) => p.test(path)));

export const resolvedPaths = (prSide = [], mainSide = []) => {
  const mainSet = new Set(mainSide);
  return [...new Set(prSide)].filter((path) => mainSet.has(path));
};

export const newLines = (addedVsHead = [], addedVsMain = []) => {
  const mainSet = new Set(addedVsMain);
  return addedVsHead.filter((line) => mainSet.has(line));
};

export const undoText = (sha, isMerge) => (isMerge ? `Undo: \`git revert -m 1 ${sha}\`` : `Undo: \`git revert ${sha}\``);
