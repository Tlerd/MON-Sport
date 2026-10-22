import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as sessionModule from '../../lib/session';
import type { ShellContextType } from '../../lib/shell-context';
import { ProfileScreen } from './ProfileScreen';

describe('ProfileScreen', () => {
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

  it('renders user details and handles logout', () => {
    const mockLogout = vi.fn();
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'Nguyễn Văn An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: mockLogout,
      refresh: vi.fn(),
      loading: false,
    });

    render(
      <MemoryRouter initialEntries={['/toi']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/toi" element={<ProfileScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByText('Nguyễn Văn An')).toBeDefined();
    expect(screen.getByText('Thông báo đẩy')).toBeDefined();

    const logoutBtn = screen.getByRole('button', { name: 'Đăng xuất' });
    fireEvent.click(logoutBtn);
    expect(mockLogout).toHaveBeenCalledTimes(1);
  });
});
