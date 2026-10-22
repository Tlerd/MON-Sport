import { cleanup, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { App } from './App';
import * as sessionModule from './session';

describe('App Shell', () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it('renders monsport logo and guest tabs for guest', () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: null,
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    render(
      <MemoryRouter initialEntries={['/']}>
        <App />
      </MemoryRouter>,
    );

    expect(screen.getByText('monsport')).toBeDefined();
    expect(screen.getByRole('button', { name: 'Đặt sân' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Phòng chờ' })).toBeDefined();
  });

  it('renders owner tabs for OWNER', () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'Bình', role: 'OWNER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    render(
      <MemoryRouter initialEntries={['/']}>
        <App />
      </MemoryRouter>,
    );

    expect(screen.getByRole('button', { name: 'Yêu cầu' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Lịch sân' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Doanh thu' })).toBeDefined();
  });

  it('renders admin web notice for ADMIN role and no tabs', () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'a1', name: 'Admin', role: 'ADMIN' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    render(
      <MemoryRouter initialEntries={['/']}>
        <App />
      </MemoryRouter>,
    );

    expect(screen.getByRole('heading', { name: 'Dùng web để quản trị' })).toBeDefined();
    expect(screen.queryByRole('button', { name: 'Đặt sân' })).toBeNull();
  });
});
