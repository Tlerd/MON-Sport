import { RECURRING_MAX_WEEKS, RECURRING_MIN_WEEKS } from '@monsport/shared';
import type { CSSProperties } from 'react';

export const fieldLabelStyle: CSSProperties = {
  display: 'block',
  font: 'var(--font-label)',
  color: 'var(--color-ink)',
  marginBottom: 'var(--space-xs)',
};

export const fieldInputStyle: CSSProperties = {
  width: '100%',
  height: '44px',
  minHeight: '44px',
  borderRadius: 'var(--radius-sm)',
  border: '1px solid var(--color-line)',
  padding: '0 var(--space-md)',
  font: 'var(--font-body)',
  color: 'var(--color-ink)',
  backgroundColor: 'var(--color-surface)',
  boxSizing: 'border-box',
};

const WEEK_OPTIONS = Array.from(
  { length: RECURRING_MAX_WEEKS - RECURRING_MIN_WEEKS + 1 },
  (_, i) => RECURRING_MIN_WEEKS + i,
);

export interface RecurringFieldsProps {
  recurring: boolean;
  weeks: number;
  onToggle: (next: boolean) => void;
  onWeeksChange: (weeks: number) => void;
}

export function RecurringFields({ recurring, weeks, onToggle, onWeeksChange }: RecurringFieldsProps) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)', minWidth: 0 }}>
      <label
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 'var(--space-sm)',
          minHeight: '44px',
          font: 'var(--font-body)',
          color: 'var(--color-ink)',
          cursor: 'pointer',
        }}
      >
        <input
          type="checkbox"
          checked={recurring}
          onChange={(e) => onToggle(e.target.checked)}
          style={{ width: '20px', height: '20px', accentColor: 'var(--color-accent)' }}
        />
        <span>Lặp lại hằng tuần</span>
      </label>

      {recurring && (
        <div style={{ minWidth: 0 }}>
          <label htmlFor="phone-booking-weeks" style={fieldLabelStyle}>
            Số tuần
          </label>
          <select
            id="phone-booking-weeks"
            value={weeks}
            onChange={(e) => onWeeksChange(Number(e.target.value))}
            style={fieldInputStyle}
          >
            {WEEK_OPTIONS.map((w) => (
              <option key={w} value={w}>
                {w} tuần
              </option>
            ))}
          </select>
        </div>
      )}
    </div>
  );
}
