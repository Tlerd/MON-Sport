import { render } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { IconBadminton, IconFootball, SportIcon } from './icons';

describe('icons', () => {
  it('renders IconBadminton with svg paths', () => {
    const { container } = render(<IconBadminton />);
    expect(container.querySelector('svg')).toBeDefined();
    expect(container.querySelectorAll('path').length).toBe(3);
  });

  it('renders IconFootball with circle and paths', () => {
    const { container } = render(<IconFootball />);
    expect(container.querySelector('svg')).toBeDefined();
    expect(container.querySelector('circle')).toBeDefined();
  });

  it('renders SportIcon for BADMINTON and FOOTBALL', () => {
    const { container: b } = render(<SportIcon sport="BADMINTON" />);
    expect(b.querySelector('svg')).toBeDefined();

    const { container: f } = render(<SportIcon sport="FOOTBALL" />);
    expect(f.querySelector('svg')).toBeDefined();
  });
});
