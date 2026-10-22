// Generates tokens.css from DESIGN.md using designmd export --format dtcg.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));

const npx = process.platform === 'win32' ? 'npx.cmd' : 'npx';
const res = spawnSync(npx, ['-y', '-p', '@google/design.md', 'designmd', 'export', '--format', 'dtcg', 'DESIGN.md'], {
  cwd: root,
  encoding: 'utf8',
  shell: true,
});

if (res.status !== 0) {
  console.error('Failed to export tokens from DESIGN.md:', res.stderr || res.stdout);
  process.exit(1);
}

const data = JSON.parse(res.stdout);

const lines = ['/* Generated from DESIGN.md, do not edit. */', ':root {'];

// Colors: --color-<name> (hex)
if (data.color) {
  for (const [name, token] of Object.entries(data.color)) {
    if (name.startsWith('$')) continue;
    const hex = token?.$value?.hex || token?.$value;
    if (hex) {
      lines.push(`  --color-${name}: ${hex.toUpperCase()};`);
    }
  }
}

// Typography: --font-<name> (font shorthand with "Be Vietnam Pro")
if (data.typography) {
  for (const [name, token] of Object.entries(data.typography)) {
    if (name.startsWith('$')) continue;
    const val = token?.$value;
    if (val) {
      const weight = val.fontWeight ?? 400;
      const size = typeof val.fontSize === 'object' ? `${val.fontSize.value}${val.fontSize.unit}` : val.fontSize;
      const lh = typeof val.lineHeight === 'number' ? `${val.lineHeight}px` : val.lineHeight;
      const family = val.fontFamily ? `"${val.fontFamily}", system-ui, sans-serif` : '"Be Vietnam Pro", system-ui, sans-serif';
      lines.push(`  --font-${name}: ${weight} ${size}/${lh} ${family};`);
    }
  }
}

// Rounded: --radius-<name>
if (data.rounded) {
  for (const [name, token] of Object.entries(data.rounded)) {
    if (name.startsWith('$')) continue;
    const val = token?.$value;
    const dim = typeof val === 'object' ? `${val.value}${val.unit}` : val;
    if (dim !== undefined) {
      lines.push(`  --radius-${name}: ${dim};`);
    }
  }
}

// Spacing: --space-<name>
if (data.spacing) {
  for (const [name, token] of Object.entries(data.spacing)) {
    if (name.startsWith('$')) continue;
    const val = token?.$value;
    const dim = typeof val === 'object' ? `${val.value}${val.unit}` : val;
    if (dim !== undefined) {
      lines.push(`  --space-${name}: ${dim};`);
    }
  }
}

// Elevation & Depth
lines.push('  --shadow-float: 0 8px 24px -8px rgba(10, 30, 20, 0.3), 0 0 0 1px rgba(10, 30, 20, 0.06);');
lines.push('  --dim-sheet: rgba(22, 32, 27, 0.4);');

lines.push('}');
lines.push('');
const cssContent = lines.join('\n');

const specified = process.argv.slice(2);
const targetApps = specified.length
  ? specified
  : ['apps/web', 'apps/mobile'].filter((appDir) => existsSync(join(root, appDir)));

for (const app of targetApps) {
  const dir = join(root, app, 'src', 'app');
  mkdirSync(dir, { recursive: true });
  const outPath = join(dir, 'tokens.css');
  writeFileSync(outPath, cssContent, 'utf8');
  console.log(`Wrote ${outPath}`);
}
