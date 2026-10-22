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
        <div className="top-brand">
          <span className="brand-badge" aria-hidden="true">MS</span>
          <span className="brand">MONSPORT</span>
        </div>
        {user && (
          <span className="who">
            <Notifications userId={user.id} refresh={booked} />
            <span className="avatar" aria-hidden="true">{initial(user.name)}</span>
            <span className="name">{user.name}</span>
            <button type="button" className="link" onClick={logout}>Đăng xuất</button>
          </span>
        )}
      </header>
      {user !== undefined && (
        user === null ? (
          <div className="hero guest-hero">
            <CourtLines />
            <div className="hero-content">
              <span className="hero-badge">Cộng đồng cầu lông & bóng đá</span>
              <h1>Đặt sân cầu lông, bóng đá</h1>
              <p>{HERO.GUEST}</p>
            </div>
          </div>
        ) : (
          <div className="task-header">
            <div className="task-header-inner">
              <span className="role-tag" aria-hidden="true">
                {user.role === 'OWNER' ? 'Chủ sân' : user.role === 'ADMIN' ? 'Quản trị' : 'Người chơi'}
              </span>
              <h1>Chào {user.name}</h1>
              <p>{HERO[user.role]}</p>
            </div>
          </div>
        )
      )}
      <main>
        {user === null && (
          <div className="view-grid guest-grid">
            <div className="view-col-side">
              <AuthPanel onLogin={setUser} />
            </div>
            <div className="view-col-main">
              <VenueBrowser notice />
              <Lobby user={null} />
            </div>
          </div>
        )}
        {user?.role === 'USER' && (
          <div className="view-grid user-grid">
            <div className="view-col-booking">
              <VenueBrowser />
              <BookingForm onBooked={() => setBooked((n) => n + 1)} />
            </div>
            <div className="view-col-matches">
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
              <div className="view-grid owner-grid">
                <OwnerRequests />
                <PhoneBookings />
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
