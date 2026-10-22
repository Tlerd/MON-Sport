import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api.ts';
import type { ShellContextType } from '../../lib/shell-context.ts';
import { OwnerRequestsScreen } from './OwnerRequestsScreen.tsx';

const mockBookings = [
  {
    id: 'req-1',
    courtId: 'court-1',
    startAt: '2026-11-20T13:00:00.000Z', // 20:00 VN
    endAt: '2026-11-20T14:00:00.000Z', // 21:00 VN
    status: 'PENDING',
    source: 'APP',
    priceTotal: 120_000,
    confirmDeadline: new Date(Date.now() + 100 * 60 * 1000).toISOString(),
    confirmedAt: null,
    cancelledAt: null,
    createdAt: '2026-11-20T12:00:00.000Z',
    paidAtVenue: false,
    customer: { name: 'An', phone: '0901234567' },
  },
];

const mockVenues = [
  {
    id: 'venue-1',
    name: 'Cầu lông A',
    address: '123 Đường 1',
    sport: 'BADMINTON',
    courts: [
      { id: 'court-1', name: 'Sân 1', priceNormal: 80000, pricePeak: 120000 },
    ],
  },
];

describe('OwnerRequestsScreen', () => {
  const mockSetTitle = vi.fn();
  const mockSetOnBack = vi.fn();
  const mockRefreshCounts = vi.fn();

  const mockContext: ShellContextType = {
    setTitle: mockSetTitle,
    setOnBack: mockSetOnBack,
    setTopBarActions: vi.fn(),
    setIsSheetOpen: vi.fn(),
    unreadNotifications: 0,
    pendingRequests: 1,
    refreshCounts: mockRefreshCounts,
  };

  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  beforeEach(() => {
    vi.spyOn(apiModule, 'api').mockImplementation((path: string) => {
      if (path.includes('/api/owner/bookings?status=PENDING')) {
        return Promise.resolve(mockBookings);
      }
      if (path.includes('/api/owner/venues')) {
        return Promise.resolve(mockVenues);
      }
      if (path.includes('/confirm') || path.includes('/reject')) {
        return Promise.resolve({ ...mockBookings[0], status: 'CONFIRMED' });
      }
      return Promise.reject(new Error(`Unhandled api: ${path}`));
    });
  });

  const renderComponent = () =>
    render(
      <MemoryRouter initialEntries={['/chu-san/yeu-cau']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/chu-san/yeu-cau" element={<OwnerRequestsScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

  it('renders pending requests as cards with all required fields', async () => {
    renderComponent();

    expect(mockSetTitle).toHaveBeenCalledWith('Yêu cầu đặt sân');

    await waitFor(() => {
      expect(screen.getByText('An')).toBeDefined();
      expect(screen.getByText(/Sân 1/)).toBeDefined();
      expect(screen.getByText('120.000đ')).toBeDefined();
      expect(screen.getByText('Từ chối')).toBeDefined();
      expect(screen.getByText('Xác nhận')).toBeDefined();
    });
  });

  it('confirms a request and removes it from the list', async () => {
    renderComponent();

    await waitFor(() => {
      expect(screen.getByText('An')).toBeDefined();
    });

    const confirmBtn = screen.getByRole('button', { name: /Xác nhận/i });
    fireEvent.click(confirmBtn);

    await waitFor(() => {
      expect(apiModule.api).toHaveBeenCalledWith('/api/owner/bookings/req-1/confirm', { method: 'POST' });
      expect(mockRefreshCounts).toHaveBeenCalled();
      expect(screen.queryByText('An')).toBeNull();
      expect(screen.getByText('Chưa có yêu cầu đặt sân nào đang chờ bạn xác nhận.')).toBeDefined();
    });
  });

  it('rejects a request and removes it from the list', async () => {
    renderComponent();

    await waitFor(() => {
      expect(screen.getByText('An')).toBeDefined();
    });

    const rejectBtn = screen.getByRole('button', { name: /Từ chối/i });
    fireEvent.click(rejectBtn);

    await waitFor(() => {
      expect(apiModule.api).toHaveBeenCalledWith('/api/owner/bookings/req-1/reject', { method: 'POST' });
      expect(mockRefreshCounts).toHaveBeenCalled();
      expect(screen.queryByText('An')).toBeNull();
      expect(screen.getByText('Chưa có yêu cầu đặt sân nào đang chờ bạn xác nhận.')).toBeDefined();
    });
  });
});
