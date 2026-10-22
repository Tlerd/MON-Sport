import type { NotificationItemView, NotificationsListResponse } from '@monsport/shared';
import { CheckCheck } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { useOutletContext } from 'react-router';
import { EmptyState } from '../../components/EmptyState.tsx';
import { api } from '../../lib/api.ts';
import { formatDay, formatTime } from '../../lib/format.ts';
import { useSession } from '../../lib/session.tsx';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function NotificationsScreen() {
  const { user } = useSession();
  const { setTitle, setOnBack, setTopBarActions, refreshCounts } = useOutletContext<ShellContextType>();

  const [items, setItems] = useState<NotificationItemView[] | null>(null);
  const [unreadCount, setUnreadCount] = useState(0);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setTitle('Thông báo');
    setOnBack(undefined);
  }, [setTitle, setOnBack]);

  const loadNotifications = useCallback(async () => {
    if (!user) {
      setItems([]);
      setLoading(false);
      return;
    }
    try {
      const res = await api<NotificationsListResponse | NotificationItemView[]>('/api/notifications');
      const normalized: NotificationItemView[] = Array.isArray(res) ? res : res.items;
      const count = Array.isArray(res) ? normalized.filter((i) => !i.readAt).length : res.unreadCount;
      setItems(normalized);
      setUnreadCount(count);
    } catch {
      setItems([]);
      setUnreadCount(0);
    } finally {
      setLoading(false);
    }
  }, [user]);

  const handleMarkAllRead = useCallback(async () => {
    try {
      await api('/api/notifications/read-all', { method: 'POST' });
      await loadNotifications();
      refreshCounts();
    } catch {
      // Ignore
    }
  }, [loadNotifications, refreshCounts]);

  useEffect(() => {
    void loadNotifications();
  }, [loadNotifications]);

  useEffect(() => {
    if (unreadCount > 0) {
      setTopBarActions(
        <button
          type="button"
          onClick={handleMarkAllRead}
          aria-label="Đọc tất cả"
          style={{
            height: '40px',
            padding: '0 var(--space-md)',
            borderRadius: 'var(--radius-full)',
            border: 'none',
            backgroundColor: 'var(--color-canvas)',
            color: 'var(--color-ink)',
            display: 'inline-flex',
            alignItems: 'center',
            gap: 'var(--space-xs)',
            font: 'var(--font-label)',
            cursor: 'pointer',
          }}
        >
          <CheckCheck size={16} aria-hidden="true" />
          <span>Đọc tất cả</span>
        </button>,
      );
    } else {
      setTopBarActions(undefined);
    }
    return () => setTopBarActions(undefined);
  }, [unreadCount, handleMarkAllRead, setTopBarActions]);

  const handleItemClick = async (item: NotificationItemView) => {
    if (item.readAt) return;
    try {
      await api(`/api/notifications/${item.id}/read`, { method: 'POST' });
      setItems((prev) =>
        prev?.map((i) => (i.id === item.id ? { ...i, readAt: new Date().toISOString() } : i)) ?? null,
      );
      setUnreadCount((c) => Math.max(0, c - 1));
      refreshCounts();
    } catch {
      // Ignore
    }
  };

  return (
    <div style={{ padding: 'var(--space-sm) 0', paddingBottom: '32px' }}>
      {loading ? null : (items ?? []).length === 0 ? (
        <EmptyState message="Chưa có thông báo nào." />
      ) : (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '1px', backgroundColor: 'var(--color-line)' }}>
          {(items ?? []).map((item) => {
            const isUnread = !item.readAt;
            return (
              <div
                key={item.id}
                onClick={() => handleItemClick(item)}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') handleItemClick(item);
                }}
                style={{
                  backgroundColor: isUnread ? 'var(--color-surface)' : 'var(--color-canvas)',
                  padding: '14px var(--space-base)',
                  display: 'flex',
                  gap: 'var(--space-md)',
                  alignItems: 'flex-start',
                  cursor: isUnread ? 'pointer' : 'default',
                }}
              >
                {isUnread && (
                  <span
                    aria-label="Chưa đọc"
                    style={{
                      width: '8px',
                      height: '8px',
                      borderRadius: 'var(--radius-full)',
                      backgroundColor: 'var(--color-primary)',
                      marginTop: '6px',
                      flex: 'none',
                    }}
                  />
                )}
                <div style={{ flex: 1, minWidth: 0 }}>
                  <b style={{ font: 'var(--font-body-strong)', color: 'var(--color-ink)', display: 'block', marginBottom: '2px' }}>
                    {item.title}
                  </b>
                  <p style={{ font: 'var(--font-body)', color: 'var(--color-ink-muted)', margin: '0 0 var(--space-xs)' }}>
                    {item.message}
                  </p>
                  <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)', fontSize: '12px' }}>
                    {formatDay(item.createdAt)} · {formatTime(item.createdAt)}
                  </span>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
