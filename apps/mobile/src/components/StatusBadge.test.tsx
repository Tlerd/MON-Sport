import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { StatusBadge } from './StatusBadge';

describe('StatusBadge', () => {
  it('renders Chờ xác nhận for WAIT status', () => {
    render(<StatusBadge status="WAIT" />);
    expect(screen.getByText('Chờ xác nhận')).toBeDefined();
  });

  it('renders Đã xác nhận for CONFIRMED status', () => {
    render(<StatusBadge status="CONFIRMED" />);
    expect(screen.getByText('Đã xác nhận')).toBeDefined();
  });

  it('renders Mở for OPEN status', () => {
    render(<StatusBadge status="OPEN" />);
    expect(screen.getByText('Mở')).toBeDefined();
  });

  it('renders Bị từ chối for REJECTED status', () => {
    render(<StatusBadge status="REJECTED" />);
    expect(screen.getByText('Bị từ chối')).toBeDefined();
  });

  it('renders custom label when provided', () => {
    render(<StatusBadge status="CONFIRMED" label="Đã duyệt" />);
    expect(screen.getByText('Đã duyệt')).toBeDefined();
  });
});
