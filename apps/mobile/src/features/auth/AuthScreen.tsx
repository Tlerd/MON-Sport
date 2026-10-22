import { PRIVACY_NOTICE, type SessionUser } from '@monsport/shared';
import { useState, type FormEvent } from 'react';
import { useLocation, useNavigate, useOutletContext } from 'react-router';
import { Chip } from '../../components/Chip.tsx';
import { api, ApiError } from '../../lib/api.ts';
import { useSession } from '../../lib/session.tsx';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function AuthScreen() {
  const navigate = useNavigate();
  const location = useLocation();
  const { login } = useSession();
  const { setTitle, setOnBack } = useOutletContext<ShellContextType>();

  const [tab, setTab] = useState<'login' | 'register'>('login');

  // Login state
  const [loginPhone, setLoginPhone] = useState('');
  const [loginPassword, setLoginPassword] = useState('');
  const [loginError, setLoginError] = useState('');
  const [loginBusy, setLoginBusy] = useState(false);

  // Register state
  const [regName, setRegName] = useState('');
  const [regPhone, setRegPhone] = useState('');
  const [regPassword, setRegPassword] = useState('');
  const [consent, setConsent] = useState(false);
  const [regError, setRegError] = useState('');
  const [regBusy, setRegBusy] = useState(false);

  useState(() => {
    setTitle('Tài khoản');
    setOnBack(() => () => navigate(-1));
  });

  const redirectAfterAuth = () => {
    const from = (location.state as { from?: string } | null)?.from || '/';
    navigate(from, { replace: true });
  };

  const handleLoginSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setLoginError('');
    setLoginBusy(true);
    try {
      const user = await api<SessionUser>('/api/auth/login', {
        method: 'POST',
        json: { phone: loginPhone, password: loginPassword },
      });
      login(user);
      redirectAfterAuth();
    } catch (err) {
      setLoginError(err instanceof ApiError ? err.message : 'Không đăng nhập được');
      setLoginBusy(false);
    }
  };

  const handleRegisterSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setRegError('');
    setRegBusy(true);
    try {
      const user = await api<SessionUser>('/api/auth/register', {
        method: 'POST',
        json: {
          name: regName,
          phone: regPhone,
          password: regPassword,
          consent,
        },
      });
      login(user);
      redirectAfterAuth();
    } catch (err) {
      setRegError(err instanceof ApiError ? err.message : 'Không tạo được tài khoản');
      setRegBusy(false);
    }
  };

  return (
    <div style={{ padding: 'var(--space-base)', display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
      {/* Tab toggle */}
      <div style={{ display: 'flex', gap: 'var(--space-sm)' }}>
        <Chip selected={tab === 'login'} onClick={() => setTab('login')}>
          Đăng nhập
        </Chip>
        <Chip selected={tab === 'register'} onClick={() => setTab('register')}>
          Tạo tài khoản
        </Chip>
      </div>

      <div
        style={{
          backgroundColor: 'var(--color-surface)',
          padding: 'var(--space-base)',
          borderRadius: 'var(--radius-md)',
        }}
      >
        {tab === 'login' ? (
          <form onSubmit={handleLoginSubmit} style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
            <h2 style={{ margin: 0, font: 'var(--font-headline-mobile)' }}>Đăng nhập</h2>

            {loginError && (
              <p style={{ margin: 0, font: 'var(--font-meta)', color: 'var(--color-status-no)' }} role="alert">
                {loginError}
              </p>
            )}

            <div>
              <label style={{ display: 'block', font: 'var(--font-label)', marginBottom: 'var(--space-xs)' }}>
                Số điện thoại
              </label>
              <input
                type="tel"
                inputMode="tel"
                autoComplete="tel"
                value={loginPhone}
                onChange={(e) => setLoginPhone(e.target.value)}
                required
                style={{
                  width: '100%',
                  height: '44px',
                  borderRadius: 'var(--radius-sm)',
                  border: '1px solid var(--color-line)',
                  padding: '0 var(--space-md)',
                  font: 'var(--font-body)',
                }}
              />
            </div>

            <div>
              <label style={{ display: 'block', font: 'var(--font-label)', marginBottom: 'var(--space-xs)' }}>
                Mật khẩu
              </label>
              <input
                type="password"
                autoComplete="current-password"
                value={loginPassword}
                onChange={(e) => setLoginPassword(e.target.value)}
                required
                style={{
                  width: '100%',
                  height: '44px',
                  borderRadius: 'var(--radius-sm)',
                  border: '1px solid var(--color-line)',
                  padding: '0 var(--space-md)',
                  font: 'var(--font-body)',
                }}
              />
            </div>

            <button
              type="submit"
              disabled={loginBusy}
              style={{
                width: '100%',
                height: '44px',
                backgroundColor: 'var(--color-primary)',
                color: 'var(--color-on-primary)',
                font: 'var(--font-body-strong)',
                borderRadius: 'var(--radius-sm)',
                border: 'none',
                cursor: loginBusy ? 'not-allowed' : 'pointer',
                opacity: loginBusy ? 0.6 : 1,
                marginTop: 'var(--space-xs)',
              }}
            >
              {loginBusy ? 'Đang đăng nhập...' : 'Đăng nhập'}
            </button>
          </form>
        ) : (
          <form onSubmit={handleRegisterSubmit} style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
            <h2 style={{ margin: 0, font: 'var(--font-headline-mobile)' }}>Tạo tài khoản</h2>

            {regError && (
              <p style={{ margin: 0, font: 'var(--font-meta)', color: 'var(--color-status-no)' }} role="alert">
                {regError}
              </p>
            )}

            <div>
              <label style={{ display: 'block', font: 'var(--font-label)', marginBottom: 'var(--space-xs)' }}>
                Tên của bạn
              </label>
              <input
                type="text"
                autoComplete="name"
                maxLength={100}
                value={regName}
                onChange={(e) => setRegName(e.target.value)}
                required
                style={{
                  width: '100%',
                  height: '44px',
                  borderRadius: 'var(--radius-sm)',
                  border: '1px solid var(--color-line)',
                  padding: '0 var(--space-md)',
                  font: 'var(--font-body)',
                }}
              />
            </div>

            <div>
              <label style={{ display: 'block', font: 'var(--font-label)', marginBottom: 'var(--space-xs)' }}>
                Số điện thoại
              </label>
              <input
                type="tel"
                inputMode="tel"
                autoComplete="tel-national"
                value={regPhone}
                onChange={(e) => setRegPhone(e.target.value)}
                required
                style={{
                  width: '100%',
                  height: '44px',
                  borderRadius: 'var(--radius-sm)',
                  border: '1px solid var(--color-line)',
                  padding: '0 var(--space-md)',
                  font: 'var(--font-body)',
                }}
              />
              <p style={{ margin: 'var(--space-xs) 0 0', font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                10 chữ số, bắt đầu bằng 0.
              </p>
            </div>

            <div>
              <label style={{ display: 'block', font: 'var(--font-label)', marginBottom: 'var(--space-xs)' }}>
                Mật khẩu
              </label>
              <input
                type="password"
                autoComplete="new-password"
                minLength={8}
                maxLength={128}
                value={regPassword}
                onChange={(e) => setRegPassword(e.target.value)}
                required
                style={{
                  width: '100%',
                  height: '44px',
                  borderRadius: 'var(--radius-sm)',
                  border: '1px solid var(--color-line)',
                  padding: '0 var(--space-md)',
                  font: 'var(--font-body)',
                }}
              />
              <p style={{ margin: 'var(--space-xs) 0 0', font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                Ít nhất 8 ký tự.
              </p>
            </div>

            <div
              style={{
                maxHeight: '120px',
                overflowY: 'auto',
                backgroundColor: 'var(--color-canvas)',
                padding: 'var(--space-sm) var(--space-md)',
                borderRadius: 'var(--radius-sm)',
                font: 'var(--font-meta)',
                color: 'var(--color-ink-muted)',
              }}
              tabIndex={0}
              aria-label="Thông báo bảo vệ dữ liệu cá nhân"
            >
              {PRIVACY_NOTICE.split('\n').map((para) => (
                <p key={para} style={{ margin: '0 0 var(--space-xs)' }}>
                  {para}
                </p>
              ))}
            </div>

            <label style={{ display: 'flex', gap: 'var(--space-xs)', alignItems: 'flex-start', font: 'var(--font-meta)' }}>
              <input
                type="checkbox"
                checked={consent}
                onChange={(e) => setConsent(e.target.checked)}
                style={{ marginTop: '3px' }}
              />
              <span>Tôi đã đọc và đồng ý với thông báo bảo vệ dữ liệu cá nhân ở trên.</span>
            </label>

            <button
              type="submit"
              disabled={!consent || regBusy}
              style={{
                width: '100%',
                height: '44px',
                backgroundColor: 'var(--color-primary)',
                color: 'var(--color-on-primary)',
                font: 'var(--font-body-strong)',
                borderRadius: 'var(--radius-sm)',
                border: 'none',
                cursor: !consent || regBusy ? 'not-allowed' : 'pointer',
                opacity: !consent || regBusy ? 0.6 : 1,
              }}
            >
              {regBusy ? 'Đang tạo tài khoản...' : 'Tạo tài khoản'}
            </button>
          </form>
        )}
      </div>
    </div>
  );
}
