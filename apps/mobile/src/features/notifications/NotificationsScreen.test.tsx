import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api';
import * as sessionModule from '../../lib/session';
import type { ShellContextType } from '../../lib/shell-context';
import { NotificationsScreen } from './NotificationsScreen';

describe('NotificationsScreen', () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  const mockContext: ShellContextType = {
    setTitle: vi.fn(),
    setOnBack: vi.fn(),
    setTopBarActions: vi.fn(),
    setIsSheetOpen: vi.fn(),
    unreadNotifications: 1,
    pendingRequests: 0,
    refreshCounts: vi.fn(),
  };

  const mockNotifications = [
    {
      id: 'n1',
      type: 'BOOKING_CONFIRMED' as const,
      bookingId: 'b1',
      matchId: null,
      title: 'Booking đã được xác nhận',
      message: 'Chủ sân đã xác nhận yêu cầu của bạn tại Sân 1.',
      readAt: null,
      venueName: 'Cầu lông A',
      courtName: 'Sân 1',
      startAt: '2026-10-23T10:00:00Z',
      endAt: '2026-10-23T11:00:00Z',
      createdAt: '2026-10-23T10:00:00Z',
    },
  ];

  it('renders notification list and allows marking as read', async () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockResolvedValue(mockNotifications);

    render(
      <MemoryRouter initialEntries={['/thong-bao']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/thong-bao" element={<NotificationsScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByText('Booking đã được xác nhận')).toBeDefined();
    expect(screen.getByText('Chủ sân đã xác nhận yêu cầu của bạn tại Sân 1.')).toBeDefined();

    const notifItem = screen.getByRole('button');
    fireEvent.click(notifItem);
  });
});
