import { formatVnd } from '@monsport/client';
import type { CourtView } from '@monsport/shared';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { SlotCellInfo } from '../../../components/slotGridModel.ts';
import { CourtPicker } from './CourtPicker.tsx';

describe('CourtPicker', () => {
  afterEach(() => {
    cleanup();
  });

  const courts: CourtView[] = [
    {
      id: 'c1',
      name: 'Sân 1',
      sport: 'BADMINTON',
      priceNormal: 50_000,
      pricePeak: 70_000,
    },
    {
      id: 'c2',
      name: 'Sân 2',
      sport: 'FOOTBALL',
      priceNormal: 200_000,
      pricePeak: 300_000,
    },
  ];

  it('AC-1: renders one card per court with sport label, price line, and free, taken, and past buttons', () => {
    const now = new Date('2026-11-20T03:15:00Z');
    const cells: Record<string, SlotCellInfo[]> = {
      c1: [
        { startMinute: 600, status: 'free' },
        { startMinute: 630, status: 'free' },
        { startMinute: 660, status: 'free' },
        { startMinute: 690, status: 'taken' },
      ],
    };

    render(
      <CourtPicker
        courts={courts}
        date="2026-11-20"
        cells={cells}
        duration={60}
        opensAt={600}
        closesAt={720}
        selectedCourtId=""
        selectedStart={null}
        onPick={vi.fn()}
        onDurationChange={vi.fn()}
        now={now}
      />,
    );

    expect(screen.getByRole('heading', { name: 'Sân 1' })).toBeTruthy();
    expect(screen.getByRole('heading', { name: 'Sân 2' })).toBeTruthy();
    expect(screen.getByText('Cầu lông')).toBeTruthy();
    expect(screen.getByText('Bóng đá')).toBeTruthy();
    expect(screen.getByText(`${formatVnd(50_000)}/giờ · cao điểm ${formatVnd(70_000)}/giờ`)).toBeTruthy();
    expect(screen.getByText(`${formatVnd(200_000)}/giờ · cao điểm ${formatVnd(300_000)}/giờ`)).toBeTruthy();

    const pastBtn = screen.getByLabelText('Sân 1 10:00 đã qua') as HTMLButtonElement;
    expect(pastBtn.disabled).toBe(true);
    expect(pastBtn.classList.contains('past')).toBe(true);

    const freeBtn = screen.getByLabelText('Sân 1 10:30 trống') as HTMLButtonElement;
    expect(freeBtn.disabled).toBe(false);
    expect(freeBtn.classList.contains('free')).toBe(true);

    const takenBtn = screen.getByLabelText('Sân 1 11:30 đã có người') as HTMLButtonElement;
    expect(takenBtn.disabled).toBe(true);
    expect(takenBtn.classList.contains('taken')).toBe(true);
  });

  it('AC-2: hides free starts that do not fit the chosen duration or span a taken slot', () => {
    const now = new Date('2026-11-20T03:00:00Z');
    const cells: Record<string, SlotCellInfo[]> = {
      c1: [
        { startMinute: 540, status: 'free' },
        { startMinute: 570, status: 'taken' },
        { startMinute: 600, status: 'free' },
        { startMinute: 630, status: 'free' },
        { startMinute: 660, status: 'free' },
        { startMinute: 690, status: 'free' },
      ],
    };

    const { rerender } = render(
      <CourtPicker
        courts={[courts[0]]}
        date="2026-11-21"
        cells={cells}
        duration={60}
        opensAt={540}
        closesAt={720}
        selectedCourtId=""
        selectedStart={null}
        onPick={vi.fn()}
        onDurationChange={vi.fn()}
        now={now}
      />,
    );

    expect(screen.queryByLabelText(/^Sân 1 09:00/)).toBeNull();
    expect((screen.getByLabelText('Sân 1 09:30 đã có người') as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByLabelText('Sân 1 10:00 trống')).toBeTruthy();
    expect(screen.getByLabelText('Sân 1 10:30 trống')).toBeTruthy();
    expect(screen.getByLabelText('Sân 1 11:00 trống')).toBeTruthy();
    expect(screen.queryByLabelText(/^Sân 1 11:30/)).toBeNull();

    rerender(
      <CourtPicker
        courts={[courts[0]]}
        date="2026-11-21"
        cells={cells}
        duration={120}
        opensAt={540}
        closesAt={720}
        selectedCourtId=""
        selectedStart={null}
        onPick={vi.fn()}
        onDurationChange={vi.fn()}
        now={now}
      />,
    );

    expect(screen.getByLabelText('Sân 1 10:00 trống')).toBeTruthy();
    expect(screen.queryByLabelText(/^Sân 1 10:30/)).toBeNull();
    expect(screen.queryByLabelText(/^Sân 1 11:00/)).toBeNull();
  });

  it('AC-3: displays time on line 1, price for the chosen duration on line 2, and Cao điểm on peak starts', () => {
    const now = new Date('2026-11-20T03:00:00Z');
    render(
      <CourtPicker
        courts={[courts[0]]}
        date="2026-11-21"
        cells={{}}
        duration={60}
        opensAt={960}
        closesAt={1140}
        selectedCourtId=""
        selectedStart={null}
        onPick={vi.fn()}
        onDurationChange={vi.fn()}
        now={now}
      />,
    );

    const chieuChip = screen.getByRole('button', { name: /^Chiều/ });
    fireEvent.click(chieuChip);
    const btn1630 = screen.getByLabelText('Sân 1 16:30 trống');
    expect(btn1630.textContent).toContain('16:30');
    expect(btn1630.textContent).toContain(formatVnd(60_000));
    expect(btn1630.textContent).not.toContain('Cao điểm');
    expect(btn1630.classList.contains('peak')).toBe(false);

    const toiChip = screen.getByRole('button', { name: /^Tối/ });
    fireEvent.click(toiChip);
    const btn1700 = screen.getByLabelText('Sân 1 17:00 trống');
    expect(btn1700.textContent).toContain('17:00');
    expect(btn1700.textContent).toContain(formatVnd(70_000));
    expect(btn1700.textContent).toContain('Cao điểm');
    expect(btn1700.classList.contains('peak')).toBe(true);
  });

  it('AC-4: one row of window chips drives every card, and a full window shows the empty state', () => {
    const now = new Date('2026-11-20T03:00:00Z');
    const cells: Record<string, SlotCellInfo[]> = {
      c1: [
        { startMinute: 360, status: 'taken' },
        { startMinute: 390, status: 'taken' },
        { startMinute: 420, status: 'taken' },
        { startMinute: 450, status: 'taken' },
      ],
    };

    render(
      <CourtPicker
        courts={courts}
        date="2026-11-21"
        cells={cells}
        duration={60}
        opensAt={360}
        closesAt={1380}
        selectedCourtId=""
        selectedStart={null}
        onPick={vi.fn()}
        onDurationChange={vi.fn()}
        now={now}
      />,
    );

    expect(screen.getAllByRole('button', { name: /^Sáng/ })).toHaveLength(1);
    expect(screen.getByRole('button', { name: 'Tối' }).getAttribute('aria-pressed')).toBe('true');

    fireEvent.click(screen.getByRole('button', { name: 'Sáng' }));
    expect(screen.getByRole('button', { name: 'Sáng' }).getAttribute('aria-pressed')).toBe('true');
    expect(screen.getByLabelText('Sân 1 08:00 trống')).toBeTruthy();
    expect(screen.getByLabelText('Sân 2 06:00 trống')).toBeTruthy();

    const emptyCells: Record<string, SlotCellInfo[]> = {
      c1: [
        { startMinute: 360, status: 'taken' },
        { startMinute: 390, status: 'taken' },
      ],
    };
    cleanup();
    render(
      <CourtPicker
        courts={[courts[0]]}
        date="2026-11-21"
        cells={emptyCells}
        duration={60}
        opensAt={360}
        closesAt={420}
        selectedCourtId=""
        selectedStart={null}
        onPick={vi.fn()}
        onDurationChange={vi.fn()}
        now={now}
      />,
    );

    expect(screen.getByText('Hết giờ trống buổi này')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Sáng · hết giờ' })).toBeTruthy();
  });

  it('AC-5: calls onPick when clicking a free start and marks the selected button with aria-pressed and class on', () => {
    const now = new Date('2026-11-20T03:00:00Z');
    const onPick = vi.fn();

    const { rerender } = render(
      <CourtPicker
        courts={courts}
        date="2026-11-21"
        cells={{}}
        duration={60}
        opensAt={1020}
        closesAt={1140}
        selectedCourtId=""
        selectedStart={null}
        onPick={onPick}
        onDurationChange={vi.fn()}
        now={now}
      />,
    );

    const btn1730 = screen.getByLabelText('Sân 1 17:30 trống');
    expect(btn1730.getAttribute('aria-pressed')).toBe('false');
    expect(btn1730.classList.contains('on')).toBe(false);

    fireEvent.click(btn1730);
    expect(onPick).toHaveBeenCalledTimes(1);
    expect(onPick).toHaveBeenCalledWith('c1', 1050);

    rerender(
      <CourtPicker
        courts={courts}
        date="2026-11-21"
        cells={{}}
        duration={60}
        opensAt={1020}
        closesAt={1140}
        selectedCourtId="c1"
        selectedStart={1050}
        onPick={onPick}
        onDurationChange={vi.fn()}
        now={now}
      />,
    );

    const selectedBtn = screen.getByLabelText('Sân 1 17:30 trống');
    expect(selectedBtn.getAttribute('aria-pressed')).toBe('true');
    expect(selectedBtn.classList.contains('on')).toBe(true);
    expect(screen.getByLabelText('Sân 1 17:00 trống').getAttribute('aria-pressed')).toBe('false');
  });

  it('AC-6: duration chips show the chosen duration and report a change', () => {
    const onDurationChange = vi.fn();
    render(
      <CourtPicker
        courts={courts}
        date="2026-11-21"
        cells={{}}
        duration={60}
        opensAt={1020}
        closesAt={1380}
        selectedCourtId=""
        selectedStart={null}
        onPick={vi.fn()}
        onDurationChange={onDurationChange}
        now={new Date('2026-11-20T03:00:00Z')}
      />,
    );
    expect(screen.getByRole('button', { name: '1 giờ' }).getAttribute('aria-pressed')).toBe('true');
    fireEvent.click(screen.getByRole('button', { name: '2 giờ' }));
    expect(onDurationChange).toHaveBeenCalledWith(120);
  });
});
