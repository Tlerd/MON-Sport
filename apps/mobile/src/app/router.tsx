import { createBrowserRouter } from 'react-router';
import { AuthScreen } from '../features/auth/AuthScreen.tsx';
import { MyBookingsScreen } from '../features/bookings/MyBookingsScreen.tsx';
import { LobbyScreen } from '../features/matches/LobbyScreen.tsx';
import { MatchDetailScreen } from '../features/matches/MatchDetailScreen.tsx';
import { NotificationsScreen } from '../features/notifications/NotificationsScreen.tsx';
import { OwnerRequestsScreen } from '../features/owner/OwnerRequestsScreen.tsx';
import { OwnerRevenueScreen } from '../features/owner/OwnerRevenueScreen.tsx';
import { OwnerScheduleScreen } from '../features/owner/OwnerScheduleScreen.tsx';
import { ProfileScreen } from '../features/profile/ProfileScreen.tsx';
import { VenueDetailScreen } from '../features/venues/VenueDetailScreen.tsx';
import { VenueListScreen } from '../features/venues/VenueListScreen.tsx';
import { App } from './App.tsx';

export const router = createBrowserRouter(
  [
    {
      path: '/',
      element: <App />,
      children: [
        { index: true, element: <VenueListScreen /> },
        { path: 'san/:venueId', element: <VenueDetailScreen /> },
        { path: 'phong-cho', element: <LobbyScreen /> },
        { path: 'phong-cho/:matchId', element: <MatchDetailScreen /> },
        { path: 'lich-cua-toi', element: <MyBookingsScreen /> },
        { path: 'thong-bao', element: <NotificationsScreen /> },
        { path: 'toi', element: <ProfileScreen /> },
        { path: 'dang-nhap', element: <AuthScreen /> },
        { path: 'chu-san/yeu-cau', element: <OwnerRequestsScreen /> },
        { path: 'chu-san/lich', element: <OwnerScheduleScreen /> },
        { path: 'chu-san/doanh-thu', element: <OwnerRevenueScreen /> },
      ],
    },
  ],
  { basename: '/app' },
);
