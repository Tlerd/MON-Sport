import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { SlotGrid } from './SlotGrid.tsx';

describe('SlotGrid', () => {
  afterEach(() => {
    cleanup();
  });
  const courts = [
    { id: 'c1', name: 'Sân 1' },
    { id: 'c2', name: 'Sân 2' },
  ];

  it('free cell calls onPick', () => {
    const onPick = vi.fn();
    render(
      <SlotGrid
        courts={courts}
        date="2026-10-24"
        onPick={onPick}
        opensAt={360}
        closesAt={480}
      />,
    );

    const freeCell = screen.getByLabelText('Sân 1 06:00 trống');
    expect(freeCell).toBeTruthy();
    expect((freeCell as HTMLButtonElement).disabled).toBe(false);

    fireEvent.click(freeCell);
    expect(onPick).toHaveBeenCalledTimes(1);
    expect(onPick).toHaveBeenCalledWith('c1', 360, expect.anything());
  });

  it('taken cell is disabled', () => {
    const onPick = vi.fn();
    const cells = {
      c1: [{ startMinute: 360, status: 'taken' as const }],
    };

    render(
      <SlotGrid
        courts={courts}
        cells={cells}
        mode="pick"
        onPick={onPick}
        opensAt={360}
        closesAt={480}
      />,
    );

    const takenCell = screen.getByLabelText('Sân 1 06:00 đã có người') as HTMLButtonElement;
    expect(takenCell.disabled).toBe(true);

    fireEvent.click(takenCell);
    expect(onPick).not.toHaveBeenCalled();
  });

  it('peak cells carry the class', () => {
    render(
      <SlotGrid
        courts={courts}
        opensAt={16 * 60} // 16:00
        closesAt={18 * 60} // 18:00
      />,
    );

    // 16:00 (960 min) is NOT peak
    const normalCell = screen.getByLabelText('Sân 1 16:00 trống');
    expect(normalCell.classList.contains('peak')).toBe(false);

    // 17:00 (1020 min) and 17:30 (1050 min) ARE peak
    const peakCell1 = screen.getByLabelText('Sân 1 17:00 trống');
    const peakCell2 = screen.getByLabelText('Sân 1 17:30 trống');
    expect(peakCell1.classList.contains('peak')).toBe(true);
    expect(peakCell2.classList.contains('peak')).toBe(true);
  });

  it('arrow keys move focus', () => {
    render(
      <SlotGrid
        courts={courts}
        opensAt={360}
        closesAt={480}
      />,
    );

    const cell1 = screen.getByLabelText('Sân 1 06:00 trống');
    const cellRight = screen.getByLabelText('Sân 1 06:30 trống');
    const cellDown = screen.getByLabelText('Sân 2 06:30 trống');

    cell1.focus();
    expect(document.activeElement).toBe(cell1);

    // ArrowRight moves focus to the next cell in the row
    fireEvent.keyDown(cell1, { key: 'ArrowRight' });
    expect(document.activeElement).toBe(cellRight);

    // ArrowDown moves focus to the cell in the court below
    fireEvent.keyDown(cellRight, { key: 'ArrowDown' });
    expect(document.activeElement).toBe(cellDown);

    // ArrowUp moves focus back up
    fireEvent.keyDown(cellDown, { key: 'ArrowUp' });
    expect(document.activeElement).toBe(cellRight);

    // ArrowLeft moves focus back left
    fireEvent.keyDown(cellRight, { key: 'ArrowLeft' });
    expect(document.activeElement).toBe(cell1);
  });
});
