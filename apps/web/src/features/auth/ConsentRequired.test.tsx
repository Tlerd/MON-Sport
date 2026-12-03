import { render, screen, fireEvent, cleanup } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ConsentRequired } from './ConsentRequired.tsx';

describe('ConsentRequired (F-044)', () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it('AC-10: without the box the button does nothing and no API call goes out', () => {
    const fetch = vi.fn();
    vi.stubGlobal('fetch', fetch);
    const onAccepted = vi.fn();
    render(<ConsentRequired onAccepted={onAccepted} onLogout={() => undefined} />);
    const button = screen.getByRole('button', { name: 'Đồng ý và tiếp tục' }) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    fireEvent.click(button);
    expect(fetch).not.toHaveBeenCalled();
    expect(onAccepted).not.toHaveBeenCalled();
  });

  it('AC-11: the Đăng xuất button calls onLogout', () => {
    const onLogout = vi.fn();
    render(<ConsentRequired onAccepted={() => undefined} onLogout={onLogout} />);
    fireEvent.click(screen.getByRole('button', { name: 'Đăng xuất' }));
    expect(onLogout).toHaveBeenCalled();
  });
});
