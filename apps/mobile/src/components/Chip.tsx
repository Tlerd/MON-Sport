import type { ButtonHTMLAttributes, ReactNode } from 'react';

export interface ChipProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  selected?: boolean;
  icon?: ReactNode;
  children: ReactNode;
  badge?: ReactNode;
}

export function Chip({ selected = false, icon, children, badge, style, ...rest }: ChipProps) {
  return (
    <button
      type="button"
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        gap: 'var(--space-xs)',
        height: '34px',
        padding: '0 var(--space-md)',
        borderRadius: 'var(--radius-full)',
        border: selected ? '1px solid var(--color-primary)' : '1px solid var(--color-line)',
        backgroundColor: selected ? 'var(--color-primary)' : 'var(--color-surface)',
        color: selected ? 'var(--color-on-primary)' : 'var(--color-ink)',
        font: 'var(--font-label)',
        cursor: 'pointer',
        whiteSpace: 'nowrap',
        flex: 'none',
        ...style,
      }}
      {...rest}
    >
      {icon && <span style={{ display: 'inline-flex', alignItems: 'center', width: '16px', height: '16px' }}>{icon}</span>}
      <span>{children}</span>
      {badge && <span style={{ opacity: 0.8, font: 'var(--font-meta)' }}>{badge}</span>}
    </button>
  );
}
