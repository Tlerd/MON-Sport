import type { HTMLAttributes, ReactNode } from 'react';
import { useBars } from '../lib/bars.tsx';

export interface ContextBarProps extends HTMLAttributes<HTMLElement> {
  children: ReactNode;
  hidden?: boolean;
}

export function ContextBar({ children, hidden: hiddenProp, style, ...rest }: ContextBarProps) {
  const { hidden: barsHidden } = useBars();
  const hidden = hiddenProp !== undefined ? hiddenProp : barsHidden;

  return (
    <nav
      style={{
        position: 'fixed',
        top: '52px',
        left: 0,
        right: 0,
        zIndex: 15,
        backgroundColor: 'var(--color-surface)',
        borderBottom: '1px solid var(--color-line)',
        display: 'flex',
        alignItems: 'center',
        gap: 'var(--space-sm)',
        padding: 'var(--space-sm) var(--space-md)',
        paddingTop: hidden
          ? 'calc(var(--space-sm) + env(safe-area-inset-top, 0px))'
          : 'var(--space-sm)',
        overflowX: 'auto',
        scrollbarWidth: 'none',
        transform: hidden ? 'translateY(-52px)' : 'translateY(0)',
        transition: 'transform 200ms cubic-bezier(.2,.8,.2,1)',
        willChange: 'transform',
        ...style,
      }}
      {...rest}
    >
      {children}
    </nav>
  );
}
