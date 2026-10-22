import { useEffect, useState, type ReactNode } from 'react';
import { Outlet, useLocation, useNavigate } from 'react-router';
import { TabBar } from '../components/TabBar.tsx';
import { TopBar } from '../components/TopBar.tsx';
import { useHideOnScroll } from '../hooks/useHideOnScroll.ts';
import { api } from '../lib/api.ts';
import type { ShellContextType } from '../lib/shell-context.ts';
import { useSession } from './session.tsx';

export type { ShellContextType };

export function App() {
  const { user } = useSession();
  const location = useLocation();
  const navigate = useNavigate();

  const [title, setTitle] = useState<string | undefined>(undefined);
  const [onBack, setOnBack] = useState<(() => void) | undefined>(undefined);
  const [topBarActions, setTopBarActions] = useState<ReactNode>(undefined);
  const [isSheetOpen, setIsSheetOpen] = useState(false);
  const [unreadNotifications, setUnreadNotifications] = useState(0);
  const [pendingRequests, setPendingRequests] = useState(0);

  const { hidden, tabHidden } = useHideOnScroll({ locked: isSheetOpen });

  const refreshCounts = async () => {
    if (!user) return;
    try {
      if (user.role === 'OWNER') {
        const reqs = await api<Array<{ status: string }>>('/api/bookings/owner-pending').catch(() => []);
        setPendingRequests(Array.isArray(reqs) ? reqs.length : 0);
      }
      const notifs = await api<Array<{ readAt: string | null }>>('/api/notifications').catch(() => []);
      if (Array.isArray(notifs)) {
        setUnreadNotifications(notifs.filter((n) => !n.readAt).length);
      }
    } catch {
      // Ignore count fetch errors
    }
  };

  useEffect(() => {
    refreshCounts();
  }, [user]);

  if (user?.role === 'ADMIN') {
    return (
      <main
        style={{
          minHeight: '100vh',
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          padding: 'var(--space-xl)',
          textAlign: 'center',
          backgroundColor: 'var(--color-surface)',
        }}
      >
        <h1 style={{ font: 'var(--font-title-mobile)', margin: '0 0 var(--space-md)' }}>
          Dùng web để quản trị
        </h1>
        <p style={{ font: 'var(--font-body)', color: 'var(--color-ink-muted)', margin: '0 0 var(--space-lg)' }}>
          Giao diện quản trị viên chỉ hỗ trợ trên trình duyệt máy tính.
        </p>
        <a
          href="/"
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            backgroundColor: 'var(--color-primary)',
            color: 'var(--color-on-primary)',
            font: 'var(--font-body-strong)',
            padding: '12px var(--space-base)',
            borderRadius: 'var(--radius-sm)',
            textDecoration: 'none',
            height: '44px',
          }}
        >
          Đến trang quản trị web
        </a>
      </main>
    );
  }

  const initial = user?.name ? user.name.trim().charAt(0).toUpperCase() : undefined;

  // Detail screen check: detail screen hides tab bar and shows back button
  const isDetailScreen = Boolean(onBack);

  return (
    <div
      style={{
        minHeight: '100vh',
        backgroundColor: 'var(--color-canvas)',
        position: 'relative',
        paddingTop: '52px',
        paddingBottom: isDetailScreen ? 'env(safe-area-inset-bottom, 0px)' : 'calc(80px + env(safe-area-inset-bottom, 0px))',
      }}
    >
      <TopBar
        title={title}
        onBack={onBack}
        actions={topBarActions}
        hidden={hidden}
      />

      <main style={{ minHeight: 'calc(100vh - 52px)' }}>
        <Outlet
          context={{
            setTitle,
            setOnBack,
            setTopBarActions,
            setIsSheetOpen,
            unreadNotifications,
            pendingRequests,
            refreshCounts,
          }}
        />
      </main>

      {!isDetailScreen && (
        <TabBar
          role={user?.role ?? null}
          activePath={location.pathname}
          onSelect={(path) => navigate(path)}
          unreadNotifications={unreadNotifications}
          pendingRequests={pendingRequests}
          userInitial={initial}
          hidden={tabHidden}
        />
      )}
    </div>
  );
}
