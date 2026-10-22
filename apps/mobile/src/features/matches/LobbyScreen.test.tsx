import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api';
import * as sessionModule from '../../lib/session';
import type { ShellContextType } from '../../lib/shell-context';
import { LobbyScreen } from './LobbyScreen';

describe('LobbyScreen', () => {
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

  const mockMatches = [
    {
      id: 'm1',
      hostId: 'u2',
      hostName: 'Chi',
      sport: 'BADMINTON' as const,
      venueId: 'v1',
      venueName: 'Cầu lông A',
      courtName: 'Sân 2',
      startAt: '2026-10-24T19:00:00+07:00',
      endAt: '2026-10-24T21:00:00+07:00',
      capacity: 4,
      joinedCount: 2,
      pricePerSlot: 40000,
      status: 'OPEN' as const,
      bookingStatus: 'CONFIRMED' as const,
    },
  ];

  it('renders match card in lobby feed with Chi tiết and Vào trận buttons', async () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockResolvedValue(mockMatches);

    render(
      <MemoryRouter initialEntries={['/phong-cho']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/phong-cho" element={<LobbyScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByText('Chi')).toBeDefined();
    expect(screen.getByText('Cầu lông A · Sân 2')).toBeDefined();
    expect(screen.getByText('Mở')).toBeDefined();
    expect(screen.getByRole('button', { name: 'Chi tiết' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Vào trận' })).toBeDefined();
  });
});
