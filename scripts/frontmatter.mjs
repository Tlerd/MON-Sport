// Strict frontmatter check for agent and skill files. Claude Code reads frontmatter leniently, but GitHub
// and Antigravity use a strict YAML parser: a plain value that holds ": ", ends with ":", or holds " #" breaks there.
// The harness test runs it on every tracked file in .claude/agents and the skills folders.

const PLAIN_START = /^[^"'|>[{&*!%@`]/;

/** Returns one failure message for each frontmatter line that a strict YAML parser rejects. */
export function frontmatterFailures(file, text) {
  const match = text.match(/^---\r?\n([\s\S]*?)\r?\n---/);
  if (!match) return [`FAIL frontmatter: ${file} has no frontmatter`];
  const failures = [];
  match[1].split(/\r?\n/).forEach((line, index) => {
    const pair = line.match(/^([A-Za-z_][\w-]*):\s+(.+)$/);
    if (!pair) return;
    const [, key, value] = pair;
    if (!PLAIN_START.test(value)) return;
    if (/:\s|:$/.test(value.trimEnd()) || /\s#/.test(value)) {
      failures.push(
        `FAIL frontmatter: ${file}:${index + 2} key "${key}" is a plain value with ": ", a final ":", or " #". ` +
          'Fix: put the value in double quotes.',
      );
    }
  });
  return failures;
}
