import { Check, Clock, Lock, Minus, Users, X } from 'lucide-react';
import type { HTMLAttributes, ReactNode } from 'react';

export type StatusType =
  | 'WAIT'
  | 'PENDING'
  | 'CONFIRMED'
  | 'REJECTED'
  | 'EXPIRED'
  | 'CANCELLED'
  | 'OPEN'
  | 'FULL'
  | string;

export interface StatusBadgeProps extends HTMLAttributes<HTMLSpanElement> {
  status: StatusType;
  label?: string;
  icon?: ReactNode;
}

interface StatusConfig {
  word: string;
  bgVar: string;
  colorVar: string;
  icon: ReactNode;
}

function resolveConfig(status: StatusType): StatusConfig {
  switch (status) {
    case 'WAIT':
    case 'PENDING':
    case 'Chờ xác nhận':
      return {
        word: 'Chờ xác nhận',
        bgVar: 'var(--color-status-wait-bg)',
        colorVar: 'var(--color-status-wait)',
        icon: <Clock size={14} aria-hidden="true" />,
      };
    case 'CONFIRMED':
    case 'Đã xác nhận':
      return {
        word: 'Đã xác nhận',
        bgVar: 'var(--color-status-ok-bg)',
        colorVar: 'var(--color-status-ok)',
        icon: <Check size={14} aria-hidden="true" />,
      };
    case 'OPEN':
    case 'Mở':
      return {
        word: 'Mở',
        bgVar: 'var(--color-status-ok-bg)',
        colorVar: 'var(--color-status-ok)',
        icon: <Users size={14} aria-hidden="true" />,
      };
    case 'REJECTED':
    case 'Bị từ chối':
      return {
        word: 'Bị từ chối',
        bgVar: 'var(--color-status-no-bg)',
        colorVar: 'var(--color-status-no)',
        icon: <X size={14} aria-hidden="true" />,
      };
    case 'EXPIRED':
    case 'Hết hạn':
      return {
        word: 'Hết hạn',
        bgVar: 'var(--color-status-off-bg)',
        colorVar: 'var(--color-status-off)',
        icon: <Minus size={14} aria-hidden="true" />,
      };
    case 'CANCELLED':
    case 'Đã hủy':
      return {
        word: 'Đã hủy',
        bgVar: 'var(--color-status-off-bg)',
        colorVar: 'var(--color-status-off)',
        icon: <Minus size={14} aria-hidden="true" />,
      };
    case 'FULL':
    case 'Đầy':
      return {
        word: 'Đầy',
        bgVar: 'var(--color-status-off-bg)',
        colorVar: 'var(--color-status-off)',
        icon: <Lock size={14} aria-hidden="true" />,
      };
    default:
      return {
        word: String(status),
        bgVar: 'var(--color-status-off-bg)',
        colorVar: 'var(--color-status-off)',
        icon: <Minus size={14} aria-hidden="true" />,
      };
  }
}

export function StatusBadge({ status, label, icon, style, ...rest }: StatusBadgeProps) {
  const config = resolveConfig(status);
  const text = label ?? config.word;
  const badgeIcon = icon ?? config.icon;

  return (
    <span
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        gap: 'var(--space-xs)',
        height: '24px',
        padding: '0 var(--space-sm)',
        borderRadius: 'var(--radius-full)',
        backgroundColor: config.bgVar,
        color: config.colorVar,
        font: 'var(--font-label)',
        lineHeight: 1,
        whiteSpace: 'nowrap',
        ...style,
      }}
      {...rest}
    >
      {badgeIcon}
      <span>{text}</span>
    </span>
  );
}
