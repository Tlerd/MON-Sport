import { useRef, type KeyboardEvent } from 'react';

export type SlotCellStatus = 'free' | 'taken' | 'mine' | 'pending' | 'confirmed';

export interface SlotCellInfo {
  startMinute: number;
  status: SlotCellStatus;
  label?: string;
  bookingId?: string;
  customerName?: string;
}

export interface CourtItem {
  id: string;
  name: string;
}

export interface SelectedSlot {
  courtId: string;
  startMinute: number;
}

export interface SlotGridProps {
  courts: CourtItem[];
  date?: string;
  cells?: Record<string, SlotCellInfo[] | Record<number, SlotCellInfo>>;
  mode?: 'pick' | 'manage';
  selected?: SelectedSlot | SelectedSlot[] | null;
  onPick?: (courtId: string, startMinute: number, cell?: SlotCellInfo) => void;
  opensAt?: number; // default 360 (06:00)
  closesAt?: number; // default 1380 (23:00)
  className?: string;
}

export const hhmm = (m: number) => {
  const h = Math.floor(m / 60);
  const mm = m % 60;
  return `${String(h).padStart(2, '0')}:${String(mm).padStart(2, '0')}`;
};

export const isPeakMinute = (m: number) => m >= 17 * 60 && m < 22 * 60;

export function SlotGrid({
  courts,
  date,
  cells = {},
  mode = 'pick',
  selected = null,
  onPick,
  opensAt = 360,
  closesAt = 1380,
  className = '',
}: SlotGridProps) {
  const gridRef = useRef<HTMLDivElement>(null);

  const totalCols = Math.max(0, Math.floor((closesAt - opensAt) / 30));
  const cols = Array.from({ length: totalCols }, (_, i) => opensAt + i * 30);

  function getCellInfo(courtId: string, minute: number): SlotCellInfo {
    const courtCells = cells[courtId];
    if (!courtCells) return { startMinute: minute, status: 'free' };

    if (Array.isArray(courtCells)) {
      const found = courtCells.find((c) => c.startMinute === minute);
      return found ?? { startMinute: minute, status: 'free' };
    }

    const found = courtCells[minute];
    return found ?? { startMinute: minute, status: 'free' };
  }

  function isSelected(courtId: string, minute: number): boolean {
    if (!selected) return false;
    if (Array.isArray(selected)) {
      return selected.some((s) => s.courtId === courtId && s.startMinute === minute);
    }
    return selected.courtId === courtId && selected.startMinute === minute;
  }

  function handleKeyDown(e: KeyboardEvent<HTMLButtonElement>, courtIdx: number, colIdx: number) {
    if (!['ArrowRight', 'ArrowLeft', 'ArrowDown', 'ArrowUp'].includes(e.key)) return;
    e.preventDefault();

    if (e.key === 'ArrowRight') {
      for (let c = colIdx + 1; c < totalCols; c++) {
        const btn = gridRef.current?.querySelector<HTMLButtonElement>(
          `button[data-court-idx="${courtIdx}"][data-col-idx="${c}"]:not(:disabled)`,
        );
        if (btn) {
          btn.focus();
          return;
        }
      }
    } else if (e.key === 'ArrowLeft') {
      for (let c = colIdx - 1; c >= 0; c--) {
        const btn = gridRef.current?.querySelector<HTMLButtonElement>(
          `button[data-court-idx="${courtIdx}"][data-col-idx="${c}"]:not(:disabled)`,
        );
        if (btn) {
          btn.focus();
          return;
        }
      }
    } else if (e.key === 'ArrowDown') {
      for (let r = courtIdx + 1; r < courts.length; r++) {
        const btn = gridRef.current?.querySelector<HTMLButtonElement>(
          `button[data-court-idx="${r}"][data-col-idx="${colIdx}"]:not(:disabled)`,
        );
        if (btn) {
          btn.focus();
          return;
        }
      }
    } else if (e.key === 'ArrowUp') {
      for (let r = courtIdx - 1; r >= 0; r--) {
        const btn = gridRef.current?.querySelector<HTMLButtonElement>(
          `button[data-court-idx="${r}"][data-col-idx="${colIdx}"]:not(:disabled)`,
        );
        if (btn) {
          btn.focus();
          return;
        }
      }
    }
  }

  return (
    <div
      ref={gridRef}
      className={`slot-grid-wrap ${className}`.trim()}
      role="region"
      aria-label={`Lưới giờ sân ${date ?? ''}`}
    >
      <div
        className="slot-grid"
        style={{
          display: 'grid',
          gridTemplateColumns: `100px repeat(${totalCols}, minmax(36px, 1fr))`,
          gap: '3px',
          alignItems: 'stretch',
        }}
      >
        {/* Header row */}
        <div className="slot-grid-corner" />
        {cols.map((minute, i) => {
          if (minute % 60 === 0) {
            return (
              <div
                key={`h-${minute}`}
                className="slot-grid-h tnum"
                style={{ gridColumn: 'span 2', fontSize: '11px', color: 'var(--color-ink-muted)' }}
              >
                {hhmm(minute)}
              </div>
            );
          }
          return null;
        })}

        {/* Court rows */}
        {courts.map((court, courtIdx) => (
          <div key={court.id} style={{ display: 'contents' }}>
            <div
              className="slot-grid-court-label"
              style={{
                fontSize: '14px',
                fontWeight: 600,
                display: 'flex',
                alignItems: 'center',
                color: 'var(--color-ink)',
              }}
            >
              {court.name}
            </div>

            {cols.map((minute, colIdx) => {
              const cell = getCellInfo(court.id, minute);
              const peak = isPeakMinute(minute);
              const sel = isSelected(court.id, minute);

              const isTaken = cell.status === 'taken' || cell.status === 'mine';
              const isPending = cell.status === 'pending';
              const isConfirmed = cell.status === 'confirmed';

              const classNames = [
                'cell',
                'slot-cell',
                peak ? 'peak' : '',
                sel ? 'sel selected' : '',
                cell.status,
              ].filter(Boolean).join(' ');

              if (mode === 'pick') {
                const disabled = isTaken || isPending || isConfirmed;
                const ariaLabel = `${court.name} ${hhmm(minute)} ${disabled ? 'đã có người' : 'trống'}`;

                return (
                  <button
                    key={`${court.id}-${minute}`}
                    type="button"
                    disabled={disabled}
                    className={classNames}
                    data-court-idx={courtIdx}
                    data-col-idx={colIdx}
                    data-court-id={court.id}
                    data-minute={minute}
                    aria-label={ariaLabel}
                    onClick={() => onPick?.(court.id, minute, cell)}
                    onKeyDown={(e) => handleKeyDown(e, courtIdx, colIdx)}
                  />
                );
              }

              // Manage mode
              const ariaLabel = `${court.name} ${hhmm(minute)} ${cell.customerName || cell.label || cell.status}`;
              const displayText = cell.customerName || cell.label || '';

              return (
                <button
                  key={`${court.id}-${minute}`}
                  type="button"
                  className={classNames}
                  data-court-idx={courtIdx}
                  data-col-idx={colIdx}
                  data-court-id={court.id}
                  data-minute={minute}
                  aria-label={ariaLabel}
                  onClick={() => onPick?.(court.id, minute, cell)}
                  onKeyDown={(e) => handleKeyDown(e, courtIdx, colIdx)}
                >
                  {displayText && <span className="cell-text">{displayText}</span>}
                </button>
              );
            })}
          </div>
        ))}
      </div>
    </div>
  );
}
