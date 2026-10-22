import { Bell, BellOff } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useNavigate, useOutletContext } from 'react-router';
import { EmptyState } from '../../components/EmptyState.tsx';
import { disablePush, enablePush, isPushOn, pushSupported } from '../../lib/push.ts';
import { useSession } from '../../lib/session.tsx';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function ProfileScreen() {
  const navigate = useNavigate();
  const { user, logout } = useSession();
  const { setTitle, setOnBack } = useOutletContext<ShellContextType>();

  const [pushActive, setPushActive] = useState<boolean>(false);
  const [pushBusy, setPushBusy] = useState<boolean>(false);
  const [pushError, setPushError] = useState<string>('');
  const canPush = pushSupported();

  useEffect(() => {
    setTitle('Tài khoản');
    setOnBack(undefined);
  }, [setTitle, setOnBack]);

  useEffect(() => {
    if (user?.id && canPush) {
      void isPushOn(user.id).then(setPushActive);
    }
  }, [user?.id, canPush]);

  if (!user) {
    return (
      <EmptyState
        message="Bạn chưa đăng nhập."
        actionLabel="Đăng nhập ngay"
        onAction={() => navigate('/dang-nhap', { state: { from: '/toi' } })}
      />
    );
  }

  const handleTogglePush = async () => {
    if (pushBusy || !user) return;
    setPushBusy(true);
    setPushError('');
    try {
      if (pushActive) {
        await disablePush();
        setPushActive(false);
      } else {
        await enablePush(user.id);
        setPushActive(true);
      }
    } catch (err) {
      setPushError((err as Error).message || 'Có lỗi khi cài đặt thông báo');
    } finally {
      setPushBusy(false);
    }
  };

  const handleLogout = async () => {
    await logout();
    navigate('/');
  };

  return (
    <div style={{ padding: 'var(--space-base)', display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
      {/* User Info Card */}
      <div
        style={{
          backgroundColor: 'var(--color-surface)',
          padding: 'var(--space-base)',
          borderRadius: 'var(--radius-md)',
          display: 'flex',
          alignItems: 'center',
          gap: 'var(--space-md)',
        }}
      >
        <span
          style={{
            width: '48px',
            height: '48px',
            borderRadius: 'var(--radius-full)',
            backgroundColor: 'var(--color-status-ok-bg)',
            color: 'var(--color-primary)',
            display: 'grid',
            placeItems: 'center',
            font: 'var(--font-headline-mobile)',
            fontWeight: 700,
          }}
        >
          {user.name.charAt(0).toUpperCase()}
        </span>
        <div style={{ flex: 1, minWidth: 0 }}>
          <b style={{ font: 'var(--font-headline-mobile)', color: 'var(--color-ink)', display: 'block' }}>
            {user.name}
          </b>
          <span style={{ font: 'var(--font-body)', color: 'var(--color-ink-muted)' }}>
            Vai trò: {user.role === 'OWNER' ? 'Chủ sân' : user.role === 'ADMIN' ? 'Quản trị viên' : 'Người chơi'}
          </span>
        </div>
      </div>

      {/* Push Notification Setting */}
      <div
        style={{
          backgroundColor: 'var(--color-surface)',
          padding: 'var(--space-base)',
          borderRadius: 'var(--radius-md)',
          display: 'flex',
          flexDirection: 'column',
          gap: 'var(--space-sm)',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)' }}>
            {pushActive ? (
              <Bell size={20} style={{ color: 'var(--color-primary)' }} aria-hidden="true" />
            ) : (
              <BellOff size={20} style={{ color: 'var(--color-ink-muted)' }} aria-hidden="true" />
            )}
            <div>
              <b style={{ font: 'var(--font-body-strong)', display: 'block', color: 'var(--color-ink)' }}>
                Thông báo đẩy
              </b>
              <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                {canPush
                  ? pushActive
                    ? 'Đang bật trên thiết bị này'
                    : 'Nhận thông báo khi có cập nhật'
                  : 'Thiết bị không hỗ trợ Web Push'}
              </span>
            </div>
          </div>

          {canPush && (
            <button
              type="button"
              disabled={pushBusy}
              onClick={handleTogglePush}
              style={{
                padding: '8px 16px',
                borderRadius: 'var(--radius-full)',
                border: 'none',
                backgroundColor: pushActive ? 'var(--color-status-ok-bg)' : 'var(--color-canvas)',
                color: pushActive ? 'var(--color-primary)' : 'var(--color-ink)',
                font: 'var(--font-label)',
                cursor: 'pointer',
              }}
            >
              {pushBusy ? 'Đang xử lý...' : pushActive ? 'Đang bật' : 'Bật'}
            </button>
          )}
        </div>

        {pushError && (
          <p style={{ margin: 0, font: 'var(--font-meta)', color: 'var(--color-status-no)' }} role="alert">
            {pushError}
          </p>
        )}
      </div>

      {/* Logout button */}
      <button
        type="button"
        onClick={handleLogout}
        style={{
          width: '100%',
          height: '44px',
          borderRadius: 'var(--radius-sm)',
          border: 'none',
          backgroundColor: 'var(--color-canvas)',
          color: 'var(--color-status-no)',
          font: 'var(--font-body-strong)',
          cursor: 'pointer',
          marginTop: 'var(--space-md)',
        }}
      >
        Đăng xuất
      </button>
    </div>
  );
}
