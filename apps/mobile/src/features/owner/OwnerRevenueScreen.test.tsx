import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api.ts';
import type { ShellContextType } from '../../lib/shell-context.ts';
import { OwnerRevenueScreen } from './OwnerRevenueScreen.tsx';

const mockVenues = [
  {
    id: 'venue-1',
    name: 'Cầu lông A',
    address: '123 Đường 1',
    sport: 'BADMINTON',
    courts: [{ id: 'court-1', name: 'Sân 1', priceNormal: 80000, pricePeak: 120000 }],
  },
  {
    id: 'venue-2',
    name: 'Bóng đá B',
    address: '456 Đường 2',
    sport: 'FOOTBALL',
    courts: [{ id: 'court-2', name: 'Sân 2', priceNormal: 150000, pricePeak: 200000 }],
  },
];

const mockFinancials = {
  revenue: 1_200_000,
  totalBookings: 10,
  paidBookings: 8,
  bookedHours: 12,
  openingHours: 30,
  occupancyRate: 0.4,
  peakHours: 8,
  normalHours: 4,
  cancellationRate: 0.1,
  rejectionRate: 0.05,
  returningCustomers: 3,
  totalCustomers: 7,
  chartData: [
    { label: 'T2 19/10', revenue: 240_000, bookedHours: 2 },
    { label: 'T3 20/10', revenue: 360_000, bookedHours: 3 },
    { label: 'T4 21/10', revenue: 600_000, bookedHours: 5 },
  ],
};

describe('OwnerRevenueScreen', () => {
  const mockSetTitle = vi.fn();
  const mockSetOnBack = vi.fn();
  const mockSetTopBarActions = vi.fn();

  const mockContext: ShellContextType = {
    setTitle: mockSetTitle,
    setOnBack: mockSetOnBack,
    setTopBarActions: mockSetTopBarActions,
    setIsSheetOpen: vi.fn(),
    unreadNotifications: 0,
    pendingRequests: 0,
    refreshCounts: vi.fn(),
  };

  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  beforeEach(() => {
    vi.spyOn(apiModule, 'api').mockImplementation((path: string) => {
      if (path.includes('/api/owner/venues') && !path.includes('/financials')) {
        return Promise.resolve(mockVenues);
      }
      if (path.includes('/financials')) {
        return Promise.resolve(mockFinancials);
      }
      return Promise.reject(new Error(`Unhandled api: ${path}`));
    });
  });

  const renderComponent = () =>
    render(
      <MemoryRouter initialEntries={['/chu-san/doanh-thu']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/chu-san/doanh-thu" element={<OwnerRevenueScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

  it('renders large week revenue and submetrics', async () => {
    renderComponent();

    expect(mockSetTitle).toHaveBeenCalledWith('Doanh thu');

    await waitFor(() => {
      expect(screen.getByText('Doanh thu tuần này')).toBeDefined();
      expect(screen.getByText('1.200.000đ')).toBeDefined();
      expect(screen.getByText(/8\/10 booking đã thu tiền/)).toBeDefined();
      expect(screen.getByText('12 giờ')).toBeDefined();
      expect(screen.getByText('40%')).toBeDefined();
    });
  });

  it('renders daily bar list without chart library', async () => {
    renderComponent();

    await waitFor(() => {
      expect(screen.getByText('Doanh thu từng ngày')).toBeDefined();
      expect(screen.getByText('T2 19/10')).toBeDefined();
      expect(screen.getByText('240.000đ')).toBeDefined();
      expect(screen.getByText('T3 20/10')).toBeDefined();
      expect(screen.getByText('360.000đ')).toBeDefined();
      expect(screen.getByText('T4 21/10')).toBeDefined();
      expect(screen.getByText('600.000đ')).toBeDefined();
    });
  });

  it('configures venue selector in top bar when multiple venues exist', async () => {
    renderComponent();

    await waitFor(() => {
      expect(mockSetTopBarActions).toHaveBeenCalled();
    });
  });
});
