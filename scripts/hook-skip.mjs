// When the Stop hook of `pnpm check` has nothing to check.
// A plan-mode session edits nothing, and its check would race the author's check on the test database.
// A dirty tree whose state key (checkout root, working tree, real index, and HEAD) already passed in `check.jsonl` also skips; this skip never applies when CI is set.
// Limit: a session that edits and then switches to plan mode before it stops also skips.
// The git hook reuses a pass of the last 30 minutes when the staged snapshot equals the tested files and HEAD is the same, and always scans secrets; CI runs the full check on each commit.
export const hookSkips = (input, treeIsClean, treePassed = false) =>
  Boolean(input.stop_hook_active) || input.permission_mode === 'plan' || treeIsClean || treePassed;
