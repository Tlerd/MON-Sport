// Proves the sync rules of scripts/docs-vi.mjs: docs/en is the source, docs/vi is its translation.

import { expect, test } from 'vitest';
import { docsStatus, enHash, finishTranslation, normalizeNamed, planRun, stamp, stampedHash, withStamp } from '../scripts/docs-vi.mjs';

const en = (text) => ({ text, hash: enHash(text) });

test('a vi file is current when its stamp holds the hash of the en file', () => {
  const source = en('# Booking\n');
  const vi = `${stamp('briefs/F-1.md', source.hash)}\n# Đặt sân\n`;
  expect(stampedHash(vi)).toBe(source.hash);
  expect(docsStatus({ 'briefs/F-1.md': source.text }, { 'briefs/F-1.md': vi })).toEqual({ missing: [], stale: [], orphan: [] });
});

test('a missing, a stale, and an orphan vi file are each reported', () => {
  const status = docsStatus(
    { 'a.md': '# A\n', 'b.md': '# B v2\n' },
    { 'b.md': `${stamp('b.md', enHash('# B v1\n'))}\n# B\n`, 'c.md': '# C\n' },
  );
  expect(status).toEqual({ missing: ['a.md'], stale: ['b.md'], orphan: ['c.md'] });
});

test('only a stamped orphan may be removed, so an unstamped vi file written by a person is kept', () => {
  const viFiles = { 'gen.md': `${stamp('gen.md', 'abc123abc123')}\n# A\n`, 'owner.md': '# Ghi chú\n' };
  expect(planRun({}, viFiles, [])).toEqual({ translate: [], kept: ['owner.md'], remove: ['gen.md'], unknown: [] });
});

test('the stamp goes after YAML frontmatter, so the frontmatter stays the first line', () => {
  const out = finishTranslation('---\nstatus: proposed\n---\n# Intake\n', 'requirements/x.md', 'abc123abc123');
  expect(out).toBe(`---\nstatus: proposed\n---\n${stamp('requirements/x.md', 'abc123abc123')}\n# Intake\n`);
  expect(stampedHash(out)).toBe('abc123abc123');
  expect(withStamp(out, 'requirements/x.md', 'def456def456')).toBe(
    `---\nstatus: proposed\n---\n${stamp('requirements/x.md', 'def456def456')}\n# Intake\n`,
  );
});

test('a run never overwrites an unstamped vi file, and removes orphans only when no file is named', () => {
  const enFiles = { 'a.md': '# A v2\n', 'b.md': '# B\n', 'c.md': '# C\n' };
  const viFiles = {
    'a.md': `${stamp('a.md', enHash('# A v1\n'))}\n# A\n`,
    'b.md': '# B do chủ sân viết\n',
    'old.md': `${stamp('old.md', 'abc123abc123')}\n# Cũ\n`,
  };
  expect(planRun(enFiles, viFiles, [])).toEqual({ translate: ['c.md', 'a.md'], kept: ['b.md'], remove: ['old.md'], unknown: [] });
  expect(planRun(enFiles, viFiles, ['b.md', 'x.md'])).toEqual({ translate: [], kept: ['b.md'], remove: [], unknown: ['x.md'] });
});

test('a named path may start with ./ or .\\ and name the en or the vi copy', () => {
  expect(normalizeNamed(['.\\docs\\vi\\known-issues.md', './docs/en/adr/0001.md', 'qa/F-1.md'])).toEqual([
    'known-issues.md',
    'adr/0001.md',
    'qa/F-1.md',
  ]);
  expect(normalizeNamed(['docs/en/a.md', 'docs/vi/a.md'])).toEqual(['a.md']);
});

test('a stamp that is not the first line is not read as the stamp', () => {
  expect(stampedHash(`<!-- vi: note -->\n${stamp('a.md', '0123456789ab')}\n`)).toBeNull();
});

test('a vi file without a stamp counts as stale', () => {
  expect(docsStatus({ 'a.md': '# A\n' }, { 'a.md': '# A\n' }).stale).toEqual(['a.md']);
});

test('the hash ignores line endings, so a CRLF checkout does not make every file stale', () => {
  expect(enHash('# A\r\nb\r\n')).toBe(enHash('# A\nb\n'));
});

test('a finished translation gets the stamp and loses a code fence wrapper, and its paths stay as written', () => {
  const out = finishTranslation(
    '```markdown\n# Quy tắc\nXem `docs/en/requirements/business-rules.md`.\n```\n',
    'briefs/F-1.md',
    'abc123',
  );
  expect(out).toBe(`${stamp('briefs/F-1.md', 'abc123')}\n# Quy tắc\nXem \`docs/en/requirements/business-rules.md\`.\n`);
});
