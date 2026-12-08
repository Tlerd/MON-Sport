import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as clientModule from '@monsport/client';
import { ApiError } from '@monsport/client';
import type { PlayerRatingView } from '@monsport/shared';
import { BarsContext, type BarsContextValue } from '../../app/bars';
import { RatingSheet } from './RatingSheet';

vi.mock('@monsport/client', async () => {
  const actual = await vi.importActual<typeof import('@monsport/client')>('@monsport/client');
  return { ...actual, api: vi.fn() };
});

const MATCH_ID = '00000000-0000-4000-8000-000000000010';
const LAN_ID = '00000000-0000-4000-8000-0000000000c1';
const MINH_ID = '00000000-0000-4000-8000-0000000000c2';

const api = () => vi.mocked(clientModule.api);

const barsValue: BarsContextValue = {
  topHidden: false,
  tabHidden: false,
  hidden: false,
  setLocked: vi.fn(),
  lock: () => () => {},
};

function renderSheet(matchId: string | null = MATCH_ID, onClose = vi.fn()) {
  return render(
    <BarsContext.Provider value={barsValue}>
      <RatingSheet matchId={matchId} onClose={onClose} />
    </BarsContext.Provider>,
  );
}

describe('RatingSheet', () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    api().mockReset();
  });

  it('AC-6: loads players, shows 5 star buttons with aria-pressed for the chosen value, Vắng mặt checkbox, Lưu button, and empty state', async () => {
    const players: PlayerRatingView[] = [
      { userId: LAN_ID, name: 'Lan', stars: 4, noShow: false },
      { userId: MINH_ID, name: 'Minh', stars: null, noShow: null },
    ];
    api().mockResolvedValueOnce(players);

    renderSheet();

    expect(await screen.findByText('Lan')).toBeDefined();
    expect(screen.getByText('Minh')).toBeDefined();
    expect(api()).toHaveBeenCalledWith(`/api/matches/${MATCH_ID}/ratings`);

    for (let n = 1; n <= 5; n++) {
      const lanBtn = screen.getByRole('button', { name: `Lan ${n} sao` });
      expect(lanBtn.style.minHeight).toBe('44px');
      expect(lanBtn.style.minWidth).toBe('44px');
      expect(lanBtn.getAttribute('aria-pressed')).toBe(n === 4 ? 'true' : 'false');

      const minhBtn = screen.getByRole('button', { name: `Minh ${n} sao` });
      expect(minhBtn.getAttribute('aria-pressed')).toBe('false');
    }

    expect(screen.getAllByRole('checkbox', { name: 'Vắng mặt' })).toHaveLength(2);
    expect(screen.getAllByRole('button', { name: 'Lưu' })).toHaveLength(2);

    cleanup();
    api().mockResolvedValueOnce([]);
    renderSheet();
    expect(await screen.findByText('Không có người chơi nào để chấm điểm')).toBeDefined();
  });

  it('AC-7: saves stars or Vắng mặt via PUT and shows "Đã lưu", or shows API error with role alert', async () => {
    const players: PlayerRatingView[] = [
      { userId: LAN_ID, name: 'Lan', stars: null, noShow: null },
    ];
    api().mockImplementation(async (path: string, init?: unknown) => {
      if (path === `/api/matches/${MATCH_ID}/ratings`) return players;
      if (path === `/api/matches/${MATCH_ID}/ratings/${LAN_ID}`) {
        const req = init as { json?: { stars: number | null; noShow: boolean } };
        return {
          userId: LAN_ID,
          name: 'Lan',
          stars: req.json?.stars ?? null,
          noShow: req.json?.noShow ?? false,
        };
      }
      throw new Error(`unexpected ${path}`);
    });

    renderSheet();
    await screen.findByText('Lan');

    fireEvent.click(screen.getByRole('button', { name: 'Lan 5 sao' }));
    fireEvent.click(screen.getByRole('button', { name: 'Lưu' }));

    await waitFor(() => {
      expect(api()).toHaveBeenCalledWith(`/api/matches/${MATCH_ID}/ratings/${LAN_ID}`, {
        method: 'PUT',
        json: { stars: 5, noShow: false },
      });
    });
    expect(await screen.findByText('Đã lưu')).toBeDefined();

    fireEvent.click(screen.getByRole('checkbox', { name: 'Vắng mặt' }));
    fireEvent.click(screen.getByRole('button', { name: 'Lưu' }));

    await waitFor(() => {
      expect(api()).toHaveBeenCalledWith(`/api/matches/${MATCH_ID}/ratings/${LAN_ID}`, {
        method: 'PUT',
        json: { stars: null, noShow: true },
      });
    });
    expect(await screen.findByText('Đã lưu')).toBeDefined();

    api().mockRejectedValueOnce(new ApiError(400, 'Trận chưa bắt đầu, chưa chấm điểm được'));
    fireEvent.click(screen.getByRole('button', { name: 'Lưu' }));

    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toBe('Trận chưa bắt đầu, chưa chấm điểm được');
  });

  it('shows a preloaded no-show as checked, with star buttons disabled and none pressed', async () => {
    api().mockResolvedValueOnce([{ userId: LAN_ID, name: 'Lan', stars: null, noShow: true }]);

    renderSheet();
    await screen.findByText('Lan');

    const checkbox = screen.getByRole('checkbox', { name: 'Vắng mặt' }) as HTMLInputElement;
    expect(checkbox.checked).toBe(true);
    for (let n = 1; n <= 5; n++) {
      const btn = screen.getByRole('button', { name: `Lan ${n} sao` }) as HTMLButtonElement;
      expect(btn.disabled).toBe(true);
      expect(btn.getAttribute('aria-pressed')).toBe('false');
    }
    expect((screen.getByRole('button', { name: 'Lưu' }) as HTMLButtonElement).disabled).toBe(false);
  });

  it('shows the API error with role alert and no player list when loading players fails', async () => {
    api().mockRejectedValueOnce(new ApiError(403, 'Bạn không ở trong trận này'));

    renderSheet();

    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toBe('Bạn không ở trong trận này');
    expect(screen.queryByText('Đang tải')).toBeNull();
    expect(screen.queryByRole('list')).toBeNull();
    expect(screen.queryByText('Không có người chơi nào để chấm điểm')).toBeNull();
  });

  it('disables Lưu until a star or Vắng mặt is chosen', async () => {
    api().mockResolvedValueOnce([{ userId: LAN_ID, name: 'Lan', stars: null, noShow: null }]);

    renderSheet();
    await screen.findByText('Lan');

    const save = screen.getByRole('button', { name: 'Lưu' }) as HTMLButtonElement;
    expect(save.disabled).toBe(true);
    fireEvent.click(save);
    expect(api()).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByRole('button', { name: 'Lan 3 sao' }));
    expect(save.disabled).toBe(false);
  });
});
