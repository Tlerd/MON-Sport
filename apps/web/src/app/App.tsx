import type { SessionUser } from '@monsport/shared';
import { useEffect, useState } from 'react';
import { AdminPanel } from '../features/admin/AdminPanel.tsx';
import { AuthPanel } from '../features/auth/AuthPanel.tsx';
import { BookingForm } from '../features/bookings/BookingForm.tsx';
import { MyBookings } from '../features/bookings/MyBookings.tsx';
import { OwnerRequests } from '../features/bookings/OwnerRequests.tsx';
import { PhoneBookings } from '../features/bookings/PhoneBookings.tsx';
import { JoinedMatches } from '../features/matches/JoinedMatches.tsx';
import { Lobby } from '../features/matches/Lobby.tsx';
import { Notifications } from '../features/notifications/Notifications.tsx';
import { FinancialDashboard } from '../features/finance/FinancialDashboard.tsx';
import { MyVenues } from '../features/venues/MyVenues.tsx';
import { VenueBrowser } from '../features/venues/VenueBrowser.tsx';
import { api } from '../lib/api.ts';
import { disablePush, resyncPush } from '../lib/push.ts';

/** The most that a logout waits for the device to stop Web Push. */
const PUSH_OFF_LIMIT_MS = 5000;

const HERO: Record<SessionUser['role'] | 'GUEST', string> = {
  GUEST: 'Chọn giờ trống, gửi yêu cầu, chủ sân xác nhận.',
  USER: 'Chọn sân và giờ chơi, rồi gửi yêu cầu cho chủ sân.',
  OWNER: 'Đơn vị của bạn và các yêu cầu đặt sân.',
  ADMIN: 'Tạo chủ sân, đơn vị và sân. Khóa tài khoản khi cần.',
};

/** Composes the features by role. */
export function App() {
  const [user, setUser] = useState<SessionUser | null | undefined>(undefined);
  const [booked, setBooked] = useState(0);
  const [ownerTab, setOwnerTab] = useState<'requests' | 'finance' | 'venues'>('requests');

  useEffect(() => {
    api<SessionUser>('/api/auth/me').then(setUser, () => setUser(null));
  }, []);

  // Brief F-014 (AC-22): once for a signed-in user, after a page load or a login.
  const userId = user?.id;
  useEffect(() => {
    if (userId) void resyncPush(userId);
  }, [userId]);

  async function logout() {
    // The device stops Web Push for this user first (AC-20). A failure or a slow answer never blocks the logout.
    let timer: ReturnType<typeof setTimeout> | undefined;
    await Promise.race([disablePush(), new Promise((resolve) => (timer = setTimeout(resolve, PUSH_OFF_LIMIT_MS)))]);
    clearTimeout(timer);
    await api('/api/auth/logout', { method: 'POST' }).catch(() => undefined);
    setUser(null);
  }

  return (
    <div className="shell">
      <header className="top">
        <div className="top-inner">
          <span className="brand">
            <span className="brand-icon" aria-hidden="true">⚡</span>
            MONSPORT
          </span>
          {user && (
            <span className="who">
              <Notifications userId={user.id} refresh={booked} />
              <span className="avatar" aria-hidden="true">{initial(user.name)}</span>
              <span className="name">{user.name}</span>
              <button type="button" className="link" onClick={logout}>Đăng xuất</button>
            </span>
          )}
        </div>
      </header>
      {user !== undefined && (
        <div className="hero">
          <CourtLines />
          <div className="hero-inner">
            <h1>{user ? `Chào ${user.name}` : 'Đặt sân cầu lông, bóng đá'}</h1>
            <p>{HERO[user?.role ?? 'GUEST']}</p>
          </div>
        </div>
      )}
      <main className={`main-content role-${(user?.role ?? (user === null ? 'GUEST' : '')).toLowerCase()}`}>
        {user === null && (
          <div className="layout-grid guest-grid">
            <div className="layout-col auth-col">
              <AuthPanel onLogin={setUser} />
            </div>
            <div className="layout-col content-col">
              <VenueBrowser notice />
              <Lobby user={null} />
            </div>
          </div>
        )}
        {user?.role === 'USER' && (
          <div className="layout-grid user-grid">
            <div className="layout-col book-col">
              <VenueBrowser />
              <BookingForm onBooked={() => setBooked((n) => n + 1)} />
            </div>
            <div className="layout-col social-col">
              <Lobby refresh={booked} user={user} onMatchChanged={() => setBooked((n) => n + 1)} />
              <JoinedMatches refresh={booked} />
              <MyBookings refresh={booked} onMatchChanged={() => setBooked((n) => n + 1)} />
            </div>
          </div>
        )}
        {user?.role === 'OWNER' && (
          <>
            <nav className="tabs" aria-label="Chức năng chủ sân">
              <button
                type="button"
                className={ownerTab === 'requests' ? 'active' : ''}
                onClick={() => setOwnerTab('requests')}
              >
                Yêu cầu đặt sân
              </button>
              <button
                type="button"
                className={ownerTab === 'finance' ? 'active' : ''}
                onClick={() => setOwnerTab('finance')}
              >
                Doanh thu
              </button>
              <button
                type="button"
                className={ownerTab === 'venues' ? 'active' : ''}
                onClick={() => setOwnerTab('venues')}
              >
                Đơn vị của tôi
              </button>
            </nav>
            {ownerTab === 'requests' && (
              <div className="layout-grid owner-grid">
                <div className="layout-col">
                  <OwnerRequests />
                </div>
                <div className="layout-col">
                  <PhoneBookings />
                </div>
              </div>
            )}
            {ownerTab === 'finance' && <FinancialDashboard />}
            {ownerTab === 'venues' && <MyVenues />}
          </>
        )}
        {user?.role === 'ADMIN' && <AdminPanel />}
      </main>
    </div>
  );
}

/** Vietnamese names put the given name last: "Nguyễn Văn An" shows "A". */
const initial = (name: string) => [...(name.normalize('NFC').trim().split(/\s+/).at(-1) ?? '')][0] ?? '';

/** A badminton court seen from above, drawn in line white: the one decoration of the app. */
function CourtLines() {
  return (
    <svg className="court-lines" viewBox="0 0 200 92" aria-hidden="true" focusable="false">
      <rect x="1" y="1" width="198" height="90" />
      <line x1="1" y1="8" x2="199" y2="8" />
      <line x1="1" y1="84" x2="199" y2="84" />
      <line x1="12" y1="1" x2="12" y2="91" />
      <line x1="188" y1="1" x2="188" y2="91" />
      <line x1="70" y1="1" x2="70" y2="91" />
      <line x1="130" y1="1" x2="130" y2="91" />
      <line x1="12" y1="46" x2="70" y2="46" />
      <line x1="130" y1="46" x2="188" y2="46" />
      <line className="net" x1="100" y1="-4" x2="100" y2="96" />
    </svg>
  );
}
