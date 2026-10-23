import type {
  NotificationItemView,
  NotificationReadAllResponse,
  NotificationReadResponse,
  NotificationsListResponse,
} from '@monsport/shared';
import { Bell } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../../lib/api.ts';
import { formatDay, formatTime } from '../../lib/format.ts';
import { PushToggle } from './PushToggle.tsx';

/**
 * Brief F-013 (UC-14): in-app notification bell, dropdown drawer, and read actions.
 * Brief F-014: the drawer holds the button for Web Push on this device. `userId` is the signed-in user.
 */
export function Notifications({ userId, refresh = 0 }: { userId: string; refresh?: number }) {
  const [data, setData] = useState<NotificationsListResponse | null>(null);
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);

  const load = useCallback(() => {
    return api<NotificationsListResponse | NotificationItemView[]>('/api/notifications')
      .then((res) => {
        const normalized: NotificationsListResponse = Array.isArray(res)
          ? { unreadCount: 0, items: res }
          : res;
        setData(normalized);
      })
      .catch(() => setData(null));
  }, []);

  useEffect(() => {
    void load();
  }, [load, refresh]);

  async function markOneRead(item: NotificationItemView) {
    if (item.readAt || busy) return;
    try {
      const res = await api<NotificationReadResponse>(`/api/notifications/${item.id}/read`, {
        method: 'POST',
      });
      setData((prev) => {
        if (!prev) return prev;
        return {
          unreadCount: Math.max(0, prev.unreadCount - 1),
          items: prev.items.map((i) => (i.id === item.id ? { ...i, readAt: res.readAt } : i)),
        };
      });
    } catch {
      // Keep state on failure
    }
  }

  async function markAllRead() {
    if (!data || data.unreadCount === 0 || busy) return;
    setBusy(true);
    try {
      await api<NotificationReadAllResponse>('/api/notifications/read-all', { method: 'POST' });
      const nowIso = new Date().toISOString();
      setData((prev) => {
        if (!prev) return prev;
        return {
          unreadCount: 0,
          items: prev.items.map((i) => ({ ...i, readAt: i.readAt ?? nowIso })),
        };
      });
    } catch {
      // Keep state on failure
    } finally {
      setBusy(false);
    }
  }

  const unreadCount = data?.unreadCount ?? 0;
  const label = unreadCount > 0 ? `Thông báo, ${unreadCount} chưa đọc` : 'Thông báo';

  return (
    <div className="notif-box">
      <button
        type="button"
        className="icon-button notif-bell"
        aria-label={label}
        aria-expanded={open}
        title={label}
        onClick={() => setOpen((prev) => !prev)}
      >
        <Bell size={20} strokeWidth={1.75} aria-hidden="true" />
        {unreadCount > 0 ? (
          <span className="count-badge notif-badge">{unreadCount}</span>
        ) : null}
      </button>

      {open && (
        <div className="notif-drawer" role="region" aria-label="Bảng thông báo">
          <div className="notif-header">
            <h2>Thông báo</h2>
            <div className="notif-actions">
              <button
                type="button"
                className="link notif-read-all"
                disabled={!data || data.unreadCount === 0 || busy}
                onClick={markAllRead}
              >
                Đánh dấu tất cả đã đọc
              </button>
              <button
                type="button"
                className="link notif-close"
                aria-label="Đóng"
                onClick={() => setOpen(false)}
              >
                Đóng
              </button>
            </div>
          </div>

          <PushToggle userId={userId} />

          {!data || data.items.length === 0 ? (
            <p className="notif-empty">Chưa có thông báo nào</p>
          ) : (
            <ul className="notif-list">
              {data?.items.map((item) => (
                <li
                  key={item.id}
                  className={`notif-item ${item.readAt ? 'read' : 'unread'}`}
                  onClick={() => markOneRead(item)}
                  role="button"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') {
                      e.preventDefault();
                      void markOneRead(item);
                    }
                  }}
                >
                  <div className="notif-item-header">
                    <span className="notif-item-title">{item.title}</span>
                    {!item.readAt && <span className="notif-dot" aria-label="Chưa đọc">Mới</span>}
                  </div>
                  <p className="notif-item-msg">{item.message}</p>
                  <div className="notif-item-time">
                    {formatTime(item.createdAt)} {formatDay(item.createdAt)}
                  </div>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}
