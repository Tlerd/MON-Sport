// Proves the decisions of scripts/ac-check.mjs: each AC that a pull request lists has a test
// whose name starts with its label.

import { expect, test } from 'vitest';
import { listedAcs, missingAcs, testedAcs, testedRustAcs } from '../scripts/ac-check.mjs';

test('the description lists the ACs it covers; an unfilled template line does not count', () => {
  const body = ['## Acceptance criteria', '- [x] AC-1: BookingForm.test.tsx "AC-1: shows"', '- [ ] AC-12: other test', '- [ ] AC-3:', 'AC-9 in prose'].join('\n');
  expect(listedAcs(body)).toEqual(['AC-1', 'AC-12']);
});

test('a letter suffix and a line without a checkbox count', () => {
  expect(listedAcs(['- [x] AC-2a: x', '- AC-4: y', 'AC-5: z', '  * AC-6: not a list item we read'].join('\n'))).toEqual(['AC-2a', 'AC-4', 'AC-5']);
});

test('a test title starts with the label, on its own line or after the call', () => {
  const text = ["it('AC-1: shows', () => {});", 'test(', "  'AC-12: long title that wraps',", '  async () => {});', "it('AC-2 and AC-3: both', () => {});", "// Brief F-008 (AC-14): comment only"].join('\n');
  expect([...testedAcs(text)].sort()).toEqual(['AC-1', 'AC-12', 'AC-2']);
});

test('a skipped test, a log line, and a comment are not tests', () => {
  const text = ["it.skip('AC-2: y', () => {});", "test.todo('AC-3: z');", "console.log('AC-4 x');", "// ('AC-5: c'"].join('\n');
  expect([...testedAcs(text)]).toEqual([]);
});

test('AC-1 does not match a test named AC-12 or AC-1a, and a missing AC is reported', () => {
  expect(missingAcs(['AC-1', 'AC-12', 'AC-4'], new Set(['AC-12']))).toEqual(['AC-1', 'AC-4']);
  expect(missingAcs(['AC-1'], testedAcs("it('AC-1a: x', () => {});"))).toEqual(['AC-1']);
  expect(missingAcs(['AC-1a'], testedAcs("it('AC-1a: x', () => {});"))).toEqual([]);
});

test('Rust test functions named ac_<n>[a-z]?_... map to AC-<n>[a-z]', () => {
  const rust = [
    '#[test]',
    'fn ac_1_creates_booking() {}',
    '#[tokio::test]',
    'async fn ac_1a_x() {}',
    '#[sqlx::test(fixtures("users"))]',
    'pub async fn ac_12b_handles_case() {}',
    '#[tokio::test(flavor = "multi_thread")]',
    'fn AC_3_uppercase() {}',
    '// fn ac_4_commented() {}',
    'fn helper_ac_5_ignored() {}',
    'fn ac_6ab_two_letters_ignored() {}',
    'fn ac_7() {}',
  ].join('\n');
  expect([...testedRustAcs(rust)].sort()).toEqual(['AC-1', 'AC-12b', 'AC-1a', 'AC-3']);
  expect(missingAcs(['AC-1a', 'AC-4'], testedRustAcs(rust))).toEqual(['AC-4']);
});

test('Rust non-test functions, ignored tests, non-test attributes, and commented attributes do not count', () => {
  const rust = [
    'fn ac_1_unattributed() {}',
    'pub async fn ac_2_unattributed_async() {}',
    '#[test]',
    '#[ignore]',
    'fn ac_3_ignored() {}',
    '#[tokio::test]',
    '#[ignore = "not ready"]',
    'async fn ac_4_ignored_reason() {}',
    '#[sqlx::test]',
    '#[ignore]',
    'async fn ac_5_sqlx_ignored() {}',
    '#[allow(dead_code)]',
    'fn ac_6_allow_only() {}',
    '// #[test]',
    'fn ac_7_commented_attr() {}',
    '#[cfg(test)]',
    'mod tests {',
    '  fn ac_8_inside_cfg_test_without_attr() {}',
    '}',
    '#[test]',
    'fn helper_between() {}',
    'fn ac_9_after_helper() {}',
    '#[tokio::test]',
    '#[allow(clippy::unwrap_used)]',
    'async fn ac_10_with_extra_attr() {}',
    '#[ignore]',
    '#[test]',
    'fn ac_11_ignore_before_test() {}',
  ].join('\n');
  expect([...testedRustAcs(rust)]).toEqual(['AC-10']);
});
