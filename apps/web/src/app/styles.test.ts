import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const css = readFileSync(resolve(import.meta.dirname, 'styles.css'), 'utf8');

describe('styles.css usability rules', () => {
  it('AC-1: defines .av-stack for avatar stack and vertical grid for .stack without overriding specific rules', () => {
    expect(css).toMatch(/\.av-stack\s*\{\s*display:\s*flex;\s*\}/);
    expect(css).toMatch(/\.av-stack\s+\.av\s*\+\s*\.av\s*\{\s*margin-left:\s*-7px;\s*\}/);
    expect(css).not.toMatch(/(?:^|\n)\s*\.stack\s*\{\s*display:\s*flex;/);
    expect(css).toMatch(/:where\(\.stack\)\s*\{[^}]*display:\s*grid;[^}]*gap:\s*14px;/);
  });

  it('AC-2: hides .top-c-mobile on desktop and shows it in a grid under the top bar at max-width 719px', () => {
    expect(css).toMatch(/\.top-c-mobile\s*\{\s*display:\s*none;\s*\}/);
    const mobileBlock = css.slice(css.indexOf('@media (max-width: 719px)'));
    expect(mobileBlock).toMatch(/\.top-c-mobile\s*\{\s*display:\s*grid;\s*\}/);
    expect(mobileBlock).toMatch(/\.top-c\s*\{[^}]*grid-auto-flow:\s*column;/);
  });

  it('AC-6: styles .top-soon compactly inside .top-c so 5 tabs fit at narrow widths', () => {
    expect(css).toMatch(/\.top-c\s+a\s+\.top-soon\s*\{/);
  });
});
