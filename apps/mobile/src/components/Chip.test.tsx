import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { Chip } from './Chip';

describe('Chip', () => {
  it('renders children and handles clicks', () => {
    const handleClick = vi.fn();
    render(<Chip onClick={handleClick}>Cầu lông</Chip>);

    const btn = screen.getByRole('button', { name: 'Cầu lông' });
    fireEvent.click(btn);
    expect(handleClick).toHaveBeenCalledTimes(1);
  });

  it('renders with selected style and badge', () => {
    render(<Chip selected badge="5">Bóng đá</Chip>);
    expect(screen.getByText('Bóng đá')).toBeDefined();
    expect(screen.getByText('5')).toBeDefined();
  });
});
