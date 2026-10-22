import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api';
import * as sessionModule from '../../lib/session';
import type { ShellContextType } from '../../lib/shell-context';
import { VenueDetailScreen } from './VenueDetailScreen';

describe('VenueDetailScreen', () => {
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

  const mockVenue = {
    id: 'v1',
    name: 'Cầu lông A',
    address: '12 Lê Lợi, Q.1',
    phone: '0912345678',
    opensAt: 17 * 60, // 17:00
    closesAt: 20 * 60, // 20:00
    courts: [
      { id: 'c1', name: 'Sân 1', sport: 'BADMINTON' as const, priceNormal: 80000, pricePeak: 120000 },
    ],
  };

  it('renders venue details, slots, and tapping a slot reveals ActionBar', async () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockImplementation((url: string) => {
      if (url.includes('/api/venues')) return Promise.resolve([mockVenue]);
      if (url.includes('/api/courts/c1/availability')) {
        return Promise.resolve({
          free: [
            {
              startAt: '2026-10-23T17:00:00+07:00',
              endAt: '2026-10-23T19:00:00+07:00',
            },
          ],
        });
      }
      if (url.includes('/api/matches')) return Promise.resolve([]);
      return Promise.resolve([]);
    });

    render(
      <MemoryRouter initialEntries={['/san/v1']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/san/:venueId" element={<VenueDetailScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByText('12 Lê Lợi, Q.1 · 17:00–20:00')).toBeDefined();
    expect(screen.getByText('Sân 1')).toBeDefined();

    // 17:00 slot is free
    const freeSlot = await screen.findByRole('button', { name: /Sân 1 17:00 trống/ });
    expect(freeSlot).toBeDefined();

    // Click free slot
    fireEvent.click(freeSlot);

    // Action bar appears
    expect(screen.getByRole('button', { name: 'Gửi yêu cầu' })).toBeDefined();

    // Click Gửi yêu cầu to open sheet
    fireEvent.click(screen.getByRole('button', { name: 'Gửi yêu cầu' }));
    expect(screen.getByRole('heading', { name: 'Gửi yêu cầu đặt sân' })).toBeDefined();
    expect(screen.getByText(/Chủ sân xác nhận trước 22:00 hôm nay/)).toBeDefined();
  });
});
