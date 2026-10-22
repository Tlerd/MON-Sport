import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api';
import * as sessionModule from '../../lib/session';
import type { ShellContextType } from '../../lib/shell-context';
import { MyBookingsScreen } from './MyBookingsScreen';

describe('MyBookingsScreen', () => {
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

  const mockBookings = [
    {
      id: 'b1',
      courtId: 'c1',
      courtName: 'Sân 1',
      venueName: 'Cầu lông A',
      startAt: new Date(Date.now() + 24 * 3600 * 1000).toISOString(),
      endAt: new Date(Date.now() + 25 * 3600 * 1000).toISOString(),
      priceTotal: 120000,
      status: 'CONFIRMED' as const,
      match: null,
    },
  ];

  it('renders upcoming bookings and allow opening match sheet', async () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockImplementation((url: string) => {
      if (url.includes('/api/bookings/mine')) return Promise.resolve(mockBookings);
      if (url.includes('/api/matches/joined')) return Promise.resolve([]);
      return Promise.resolve([]);
    });

    render(
      <MemoryRouter initialEntries={['/lich-cua-toi']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/lich-cua-toi" element={<MyBookingsScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByText('Cầu lông A · Sân 1')).toBeDefined();
    expect(screen.getByText('Đã xác nhận')).toBeDefined();

    const openMatchBtn = screen.getByRole('button', { name: 'Mở trận' });
    fireEvent.click(openMatchBtn);

    expect(screen.getByRole('heading', { name: 'Mở trận giao lưu' })).toBeDefined();
    expect(screen.getByText('Số người chơi tối đa')).toBeDefined();
  });
});
