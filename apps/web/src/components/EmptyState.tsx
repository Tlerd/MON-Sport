import type { ReactNode } from 'react';
import { NavLink, useInRouterContext } from 'react-router';

export interface EmptyStateProps {
  message: string;
  description?: string;
  actionText?: string;
  onAction?: () => void;
  actionHref?: string;
  icon?: ReactNode;
  className?: string;
}

export function EmptyState({
  message,
  description,
  actionText,
  onAction,
  actionHref,
  icon,
  className = '',
}: EmptyStateProps) {
  const inRouter = useInRouterContext();
  return (
    <div className={`empty ${className}`.trim()}>
      {icon && <div className="empty-ball" aria-hidden="true">{icon}</div>}
      <p>{message}</p>
      {description && <p className="dim small">{description}</p>}
      {actionText && (
        actionHref ? (
          inRouter ? (
            <NavLink to={actionHref} className="btn lime">
              {actionText}
            </NavLink>
          ) : (
            <a href={actionHref} className="btn lime">
              {actionText}
            </a>
          )
        ) : (
          <button
            type="button"
            className="btn lime"
            onClick={onAction}
          >
            {actionText}
          </button>
        )
      )}
    </div>
  );
}
