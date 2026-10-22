import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api';
import * as sessionModule from '../../lib/session';
import type { ShellContextType } from '../../lib/shell-context';
import { MatchDetailScreen } from './MatchDetailScreen';

describe('MatchDetailScreen', () => {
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

  const mockDetail = {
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
    players: [
      { userId: 'u2', name: 'Chi', phone: null, joinedAt: '2026-10-23T10:00:00Z' },
      { userId: 'u3', name: 'Hải', phone: null, joinedAt: '2026-10-23T11:00:00Z' },
    ],
  };

  it('renders players list and Vào trận action for non-joined user', async () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockResolvedValue(mockDetail);

    render(
      <MemoryRouter initialEntries={['/phong-cho/m1']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/phong-cho/:matchId" element={<MatchDetailScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByText('Chi')).toBeDefined();
    expect(screen.getByText('Hải')).toBeDefined();
    expect(screen.getByRole('button', { name: 'Vào trận' })).toBeDefined();
  });

  it('renders Hủy trận for host', async () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u2', name: 'Chi', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockResolvedValue(mockDetail);

    render(
      <MemoryRouter initialEntries={['/phong-cho/m1']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/phong-cho/:matchId" element={<MatchDetailScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByRole('button', { name: 'Hủy trận' })).toBeDefined();
  });
});
