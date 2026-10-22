import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { Sheet } from './Sheet';

describe('Sheet', () => {
  it('renders title, content, and primary action when open is true', () => {
    const handleClose = vi.fn();
    const handlePrimary = vi.fn();

    render(
      <Sheet
        open
        onClose={handleClose}
        title="Gửi yêu cầu"
        primaryAction={{ label: 'Xác nhận gửi', onClick: handlePrimary }}
      >
        <p>Chi tiết booking</p>
      </Sheet>,
    );

    expect(screen.getByRole('heading', { name: 'Gửi yêu cầu' })).toBeDefined();
    expect(screen.getByText('Chi tiết booking')).toBeDefined();

    const submitBtn = screen.getByRole('button', { name: 'Xác nhận gửi' });
    fireEvent.click(submitBtn);
    expect(handlePrimary).toHaveBeenCalledTimes(1);

    const closeBtn = screen.getByRole('button', { name: 'Đóng' });
    fireEvent.click(closeBtn);
    expect(handleClose).toHaveBeenCalledTimes(1);
  });

  it('closes on Escape key press', () => {
    const handleClose = vi.fn();
    render(
      <Sheet open onClose={handleClose} title="Tiêu đề">
        <div>Nội dung</div>
      </Sheet>,
    );

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(handleClose).toHaveBeenCalledTimes(1);
  });

  it('renders nothing when open is false', () => {
    const { container } = render(
      <Sheet open={false} onClose={vi.fn()} title="Tiêu đề">
        <div>Nội dung</div>
      </Sheet>,
    );
    expect(container.firstChild).toBeNull();
  });
});
