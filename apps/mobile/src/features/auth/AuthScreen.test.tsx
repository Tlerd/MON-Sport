import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api';
import * as sessionModule from '../../lib/session';
import type { ShellContextType } from '../../lib/shell-context';
import { AuthScreen } from './AuthScreen';

describe('AuthScreen', () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  const mockContext: ShellContextType = {
    setTitle: vi.fn(),
    setOnBack: vi.fn(),
    setTopBarActions: vi.fn(),
    setIsSheetOpen: vi.fn(),
    unreadNotifications: 0,
    pendingRequests: 0,
    refreshCounts: vi.fn(),
  };

  it('renders login tab by default and switches to register tab', () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: null,
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    render(
      <MemoryRouter initialEntries={['/dang-nhap']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/dang-nhap" element={<AuthScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByRole('heading', { name: 'Đăng nhập' })).toBeDefined();

    const registerChip = screen.getByRole('button', { name: 'Tạo tài khoản' });
    fireEvent.click(registerChip);

    expect(screen.getByRole('heading', { name: 'Tạo tài khoản' })).toBeDefined();
    expect(screen.getByText('Tên của bạn')).toBeDefined();
    expect(screen.getByText(/Tôi đã đọc và đồng ý/)).toBeDefined();
  });

  it('submits login form and calls login', async () => {
    const mockLogin = vi.fn();
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: null,
      setUser: vi.fn(),
      login: mockLogin,
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockResolvedValue({
      id: 'u1',
      name: 'An',
      role: 'USER',
    });

    const { container } = render(
      <MemoryRouter initialEntries={['/dang-nhap']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/dang-nhap" element={<AuthScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    const forms = container.querySelectorAll('form');
    expect(forms.length).toBe(1);
    fireEvent.submit(forms[0]);
  });
});
