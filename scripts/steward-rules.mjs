// Pure decision rules for scripts/ci-autofix.mjs (no filesystem or process calls).

export const LABEL = 'agent-autofix';
export const MARKER = '<!-- agent-autofix';
export const MAX_ATTEMPTS = 2;
export const COMMAND_MODELS = ['hydrogen', 'argon', 'neon', 'carbon'];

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
const REVIEW_ACCEPTED = /<!--\s*review-accepted\s+head=([0-9a-f]{7,40})\s*-->/g;
const STEWARD_TAG = /^\s*<!--\s*agent-autofix(:give-up|:stop)?([^>]*?)-->/;
const COMMAND_MODEL_LIST = COMMAND_MODELS.join('|');
const COMMAND_PATTERN = new RegExp(
  `^(gemini-4-(?:${COMMAND_MODEL_LIST})-(?:low|medium|high)|${COMMAND_MODEL_LIST})(?:[ \\t]*:(?:[ \\t]+|\\r?\\n)|[ \\t]*\\r?\\n)([\\s\\S]*)$`,
  'i',
);

const sameHead = (a, b) => Boolean(a && b && a.length >= 7 && b.length >= 7 && (a.startsWith(b) || b.startsWith(a)));

const createdMs = (c) => {
  const t = c.createdAt ? Date.parse(c.createdAt) : 0;
  return Number.isNaN(t) ? 0 : t;
};

const byCreatedAt = (a, b) => createdMs(a) - createdMs(b);

export function scrub(text = '') {
  return String(text ?? '').replaceAll('<!--', '<!- -').replaceAll('-->', '- ->');
}

export function fence(text = '', tag = '', max = 0) {
  const close = `</${tag}>`;
  let clean = String(text ?? '');
  while (clean.includes(close)) clean = clean.replaceAll(close, '');
  return max > 0 ? clean.slice(-max) : '';
}

export function stewardMarker(body = '') {
  const match = STEWARD_TAG.exec(body ?? '');
  if (!match) return null;
  const suffix = match[1] ?? '';
  const attrs = match[2] ?? '';
  const kind = /\bkind=([a-z]+)/.exec(attrs)?.[1] ?? 'ci';
  const cmd = /\bcmd=(\S+)/.exec(attrs)?.[1] ?? null;
  const type = suffix === ':give-up' ? 'give-up' : suffix === ':stop' ? 'stop' : cmd ? 'cmd' : 'attempt';
  return { type, kind, cmd };
}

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

/** Parses a model command such as `carbon: <instruction>` from a PR comment body, or returns null. */
export function parseCommand(body = '') {
  const text = String(body ?? '').trim();
  if (text.includes('<!--')) return null;
  const match = COMMAND_PATTERN.exec(text);
  if (!match) return null;
  const rest = match[2].trim();
  if (!rest) return null;
  if (/^stop[.!]?$/i.test(rest)) return { kind: 'stop' };
  const rawModel = match[1].toLowerCase();
  const model = rawModel.startsWith('gemini-4-') ? rawModel : `gemini-4-${rawModel}-high`;
  return { kind: 'run', text: rest, model };
}

/** Comment ids already handled via `cmd=<id>` inside a steward marker comment. */
export function handledCommandIds(comments = []) {
  const ids = new Set();
  for (const c of comments) {
    if (!TRUSTED.has(c.authorAssociation)) continue;
    const marker = stewardMarker(c.body);
    if (marker?.cmd) ids.add(marker.cmd);
  }
  return ids;
}

/** Picks the next unhandled model command from allowed authors: latest stop wins, else oldest run. */
export function pendingCommand(comments = [], authors = []) {
  const allowed = new Set(authors);
  const handled = handledCommandIds(comments);
  const ordered = [...comments].sort(byCreatedAt);
  let stopAt = null;
  for (const c of ordered) {
    if (!TRUSTED.has(c.authorAssociation)) continue;
    if (stewardMarker(c.body)?.type !== 'stop') continue;
    const t = createdMs(c);
    if (stopAt === null || t > stopAt) stopAt = t;
  }
  const runs = [];
  let latestStop = null;
  for (const c of ordered) {
    if (stopAt !== null && createdMs(c) <= stopAt) continue;
    if (!allowed.has(c.author?.login) || handled.has(c.id)) continue;
    const cmd = parseCommand(c.body);
    if (!cmd) continue;
    if (cmd.kind === 'stop') latestStop = { id: c.id, kind: 'stop' };
    else runs.push({ id: c.id, kind: 'run', text: cmd.text, model: cmd.model });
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
    const body = c.body ?? '';
    for (const accepted of body.matchAll(REVIEW_ACCEPTED)) {
      if (sameHead(headSha, accepted[1])) return null;
    }
    const marker = [...body.matchAll(REVIEW_MARKER)].at(-1);
    if (!marker || !sameHead(headSha, marker[1])) continue;
    latest = { body: c.body, high: Number(marker[2]), medium: Number(marker[3]) };
  }
  if (!latest || latest.high + latest.medium === 0) return null;
  return latest.body;
}

/** Attempts left in the current round for a task kind. A give-up comment resets that kind only. */
export function attemptsLeft(comments = [], kind = 'ci') {
  let used = 0;
  for (const c of comments) {
    if (!TRUSTED.has(c.authorAssociation)) continue;
    const marker = stewardMarker(c.body);
    if (!marker || (marker.type !== 'attempt' && marker.type !== 'give-up')) continue;
    if (marker.kind !== kind) continue;
    if (marker.type === 'give-up') used = 0;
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

  if (pr.mergeable === 'CONFLICTING' && (!pr.baseRefName || pr.baseRefName === 'main')) {
    return { action: 'conflict', reason: 'has a merge conflict' };
  }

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

export function agentChanges(autoEntries, headEntries, conflicted = []) {
  const conflictedSet = new Set(conflicted);
  const paths = new Set([...autoEntries.keys(), ...headEntries.keys(), ...conflictedSet]);
  const changes = [];
  for (const path of paths) {
    if (conflictedSet.has(path)) {
      changes.push([headEntries.has(path) ? 'M' : 'D', path]);
      continue;
    }
    const autoBlob = autoEntries.get(path);
    const headBlob = headEntries.get(path);
    if (autoBlob === headBlob) continue;
    if (autoBlob === undefined) changes.push(['A', path]);
    else if (headBlob === undefined) changes.push(['D', path]);
    else changes.push(['M', path]);
  }
  return changes;
}

export function undoText(base, head, isMerge, count) {
  if (isMerge) return `Undo: \`git revert -m 1 ${head}\``;
  if (count > 1) return `Undo: \`git revert --no-edit ${base.slice(0, 7)}..${head}\``;
  return `Undo: \`git revert ${head}\``;
}
