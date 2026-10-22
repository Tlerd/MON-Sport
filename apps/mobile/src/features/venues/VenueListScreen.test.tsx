import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api';
import type { ShellContextType } from '../../lib/shell-context';
import { VenueListScreen } from './VenueListScreen';

describe('VenueListScreen', () => {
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

  const mockVenues = [
    {
      id: 'v1',
      name: 'Cầu lông A',
      address: '12 Lê Lợi, Q.1',
      phone: '0912345678',
      opensAt: 360,
      closesAt: 1380,
      courts: [
        { id: 'c1', name: 'Sân 1', sport: 'BADMINTON' as const, priceNormal: 80000, pricePeak: 120000 },
        { id: 'c2', name: 'Sân 2', sport: 'BADMINTON' as const, priceNormal: 80000, pricePeak: 120000 },
      ],
    },
    {
      id: 'v2',
      name: 'Bóng đá B',
      address: '45 Nguyễn Huệ',
      phone: '0987654321',
      opensAt: 420,
      closesAt: 1320,
      courts: [
        { id: 'c3', name: 'Sân cỏ nhân tạo', sport: 'FOOTBALL' as const, priceNormal: 300000, pricePeak: 500000 },
      ],
    },
  ];

  it('renders sport filter chips and venue list with 3-line cards', async () => {
    vi.spyOn(apiModule, 'api').mockResolvedValue(mockVenues);

    render(
      <MemoryRouter initialEntries={['/']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route index element={<VenueListScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(screen.getByRole('button', { name: 'Tất cả' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Cầu lông' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Bóng đá' })).toBeDefined();

    expect(await screen.findByText('Cầu lông A')).toBeDefined();
    expect(screen.getByText('Bóng đá B')).toBeDefined();

    expect(screen.getByText('2 sân · 12 Lê Lợi, Q.1')).toBeDefined();
    expect(screen.getByText('80k–120k/giờ')).toBeDefined();

    // Filter by Badminton
    fireEvent.click(screen.getByRole('button', { name: 'Cầu lông' }));
    expect(screen.getByText('Cầu lông A')).toBeDefined();
    expect(screen.queryByText('Bóng đá B')).toBeNull();
  });
});
