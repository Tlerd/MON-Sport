#!/usr/bin/env node
// Posts the output of a Reviewer run as a pull request comment, in full, so nobody copies it by hand.
// node scripts/review-post.mjs <pr> <reviewer-output-file> [--note "<last review text>"]
// It refuses when the marker of the file does not name the current head of the pull request.
// The session model still checks each finding first and writes its decision in --note.

import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { sameHead as headsMatch } from './approval-policy.mjs';

const MARKER = /<!--\s*review\s+head=([0-9a-f]{7,40})\s+high=(\d+)\s+medium=(\d+)\s*-->/g;

export function lastMarker(text) {
  const m = [...text.matchAll(MARKER)].at(-1);
  return m ? { head: m[1], high: Number(m[2]), medium: Number(m[3]) } : null;
}

export const stripNoise = (text) =>
  text
    .split(/\r?\n/)
    .filter((line) => !/^agy-run: /.test(line) && !/^exit \d+$/.test(line))
    .join('\n')
    .trim();

export const sameHead = (marker, head) => Boolean(marker) && headsMatch(marker.head, head);

export function buildComment(output, note) {
  const marker = lastMarker(output);
  const body = stripNoise(output).replace(MARKER, '').trim();
  return [
    'Reviewer (agy), full output:',
    '',
    body,
    '',
    note ? `Last review (session model): ${note}` : '',
    '',
    marker ? `<!-- review head=${marker.head} high=${marker.high} medium=${marker.medium} -->` : '',
    '',
  ].join('\n');
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const [pr, file] = process.argv.slice(2);
  const noteAt = process.argv.indexOf('--note');
  const note = noteAt > 0 ? process.argv[noteAt + 1] : '';
  if (!pr || !file) {
    console.error('usage: node scripts/review-post.mjs <pr> <reviewer-output-file> [--note "<text>"]');
    process.exit(1);
  }
  const output = readFileSync(file, 'utf8');
  const marker = lastMarker(output);
  const view = spawnSync('gh', ['pr', 'view', pr, '--json', 'headRefOid', '--jq', '.headRefOid'], { encoding: 'utf8' });
  const head = (view.stdout ?? '').trim();
  if (view.status !== 0 || !head) {
    console.error(`review-post: cannot read the head of #${pr}\n${view.stderr ?? ''}`);
    process.exit(1);
  }
  if (!sameHead(marker, head)) {
    console.error(`review-post: the marker head ${marker?.head ?? '(none)'} is not the head ${head} of #${pr}. Review the new head first.`);
    process.exit(1);
  }
  const path = join(mkdtempSync(join(tmpdir(), 'review-post-')), 'comment.md');
  writeFileSync(path, buildComment(output, note));
  const posted = spawnSync('gh', ['pr', 'comment', pr, '--body-file', path], { encoding: 'utf8' });
  process.stdout.write(posted.stdout);
  process.stderr.write(posted.stderr);
  process.exit(posted.status ?? 1);
}
