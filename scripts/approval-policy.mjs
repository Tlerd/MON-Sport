const VALID_MODES = new Set(['observe', 'enforce']);
const VALID_REQUIREMENTS = new Set(['rule-review', 'human']);
const TRUSTED = new Set(['OWNER', 'MEMBER', 'COLLABORATOR']);
const RULE_REVIEW_MARKER = /<!--\s*rule-review\s+head=([0-9a-f]{7,40})\s+high=(\d+)\s+medium=(\d+)\s*-->/g;
const RULE_REVIEW_ACCEPTED_MARKER = /<!--\s*rule-review-accepted\s+head=([0-9a-f]{7,40})\s*-->/g;

export const sameHead = (a, b) =>
  typeof a === 'string' && typeof b === 'string' && a.length >= 7 && b.length >= 7 && (a.startsWith(b) || b.startsWith(a));

export function parsePolicy(text) {
  if (text === null || text === undefined || (typeof text === 'string' && text.trim() === '')) {
    return { policy: null, errors: [] };
  }
  let raw;
  try {
    raw = JSON.parse(text);
  } catch (err) {
    return { policy: null, errors: [`not valid JSON: ${err.message}`] };
  }
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
    return { policy: null, errors: ['policy must be a JSON object'] };
  }
  const errors = [];
  if (!VALID_MODES.has(raw.mode)) {
    errors.push('mode must be "observe" or "enforce"');
  }
  if (!Array.isArray(raw.rules)) {
    errors.push('rules must be an array');
  } else {
    raw.rules.forEach((rule, index) => {
      if (!rule || typeof rule !== 'object' || Array.isArray(rule)) {
        errors.push(`rules[${index}] must be an object`);
        return;
      }
      if (typeof rule.name !== 'string' || rule.name.trim() === '') {
        errors.push(`rules[${index}].name must be a non-empty string`);
      }
      if (!Array.isArray(rule.paths) || rule.paths.length === 0 || rule.paths.some((p) => typeof p !== 'string' || p.trim() === '')) {
        errors.push(`rules[${index}].paths must be a non-empty array of strings`);
      }
      if (!Array.isArray(rule.require) || rule.require.length === 0) {
        errors.push(`rules[${index}].require must be a non-empty array`);
      } else {
        for (const req of rule.require) {
          if (!VALID_REQUIREMENTS.has(req)) {
            errors.push(`rules[${index}].require contains unknown requirement "${String(req)}"`);
          }
        }
      }
    });
  }
  return { policy: errors.length ? null : raw, errors };
}

export function matchesPath(pattern, file) {
  if (typeof pattern !== 'string' || typeof file !== 'string') return false;
  return pattern.endsWith('/') ? file.startsWith(pattern) : file === pattern;
}

export function changedPaths(items = []) {
  const paths = new Set();
  for (const item of items ?? []) {
    if (typeof item === 'string') {
      if (item) paths.add(item);
      continue;
    }
    if (!item || typeof item !== 'object') continue;
    if (typeof item.filename === 'string' && item.filename) paths.add(item.filename);
    if (typeof item.previous_filename === 'string' && item.previous_filename) paths.add(item.previous_filename);
    if (typeof item.path === 'string' && item.path) paths.add(item.path);
  }
  return [...paths];
}

export function requirementsFor(policy, files) {
  if (!policy || !Array.isArray(policy.rules)) return [];
  const fileList = changedPaths(files);
  const triggered = [];
  for (const rule of policy.rules) {
    const matched = fileList.filter((file) => rule.paths.some((pattern) => matchesPath(pattern, file)));
    if (!matched.length) continue;
    for (const requirement of rule.require) {
      triggered.push({ requirement, rule: rule.name, files: matched });
    }
  }
  return triggered;
}

function commentMarkers(body) {
  const reviews = [...body.matchAll(RULE_REVIEW_MARKER)].map((m) => ({
    index: m.index,
    kind: 'review',
    head: m[1],
    high: Number(m[2]),
    medium: Number(m[3]),
  }));
  const accepts = [...body.matchAll(RULE_REVIEW_ACCEPTED_MARKER)].map((m) => ({
    index: m.index,
    kind: 'accepted',
    head: m[1],
  }));
  return [...reviews, ...accepts].sort((a, b) => a.index - b.index);
}

function hasCleanRuleReview(pr) {
  const headOid = pr?.headRefOid ?? '';
  const trusted = (pr?.comments ?? []).filter((c) => TRUSTED.has(c.authorAssociation));
  const reviewedHeads = new Set();
  let latestReview = null;
  let latestReviewPos = -1;
  let latestAcceptedPos = -1;
  let pos = 0;

  for (const comment of trusted) {
    for (const marker of commentMarkers(comment.body ?? '')) {
      pos += 1;
      if (marker.kind === 'review') {
        reviewedHeads.add(marker.head.slice(0, 7));
        if (sameHead(headOid, marker.head)) {
          latestReview = marker;
          latestReviewPos = pos;
        }
      } else if (sameHead(headOid, marker.head)) {
        latestAcceptedPos = pos;
      }
    }
  }

  if (!latestReview) return false;
  if (latestReview.high === 0 && latestReview.medium === 0) return true;
  if (reviewedHeads.size < 2) return false;
  return latestAcceptedPos > latestReviewPos;
}

export function policyBlockers(pr, requirements = [], { human = false, number } = {}) {
  const sha7 = (pr?.headRefOid ?? '').slice(0, 7);
  const prNumber = number ?? pr?.number ?? '<n>';
  const blockers = [];
  let ruleReviewClean;
  for (const req of requirements) {
    if (req.requirement === 'human') {
      if (!human) {
        const sample = req.files.slice(0, 3).join(', ');
        blockers.push(`${req.rule} changes ${sample} need the owner: the owner merges with node scripts/merge.mjs ${prNumber} --human`);
      }
    } else if (req.requirement === 'rule-review') {
      if (ruleReviewClean === undefined) ruleReviewClean = hasCleanRuleReview(pr);
      if (!ruleReviewClean) {
        blockers.push(`${req.rule} changes need a clean rule-review marker for head ${sha7}; run skill rule-review`);
      }
    }
  }
  return blockers;
}

export function decide(baseBlockers = [], policyBlockersList = [], mode = 'observe') {
  if (mode === 'enforce') {
    return { blockers: [...baseBlockers, ...policyBlockersList], observed: [] };
  }
  return { blockers: [...baseBlockers], observed: [...policyBlockersList] };
}
