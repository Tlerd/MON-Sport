import type { SessionUser } from '@monsport/shared';
import { createContext, useContext, useEffect, useState, type ReactNode } from 'react';
import { api } from './api.ts';
import { disablePush, resyncPush } from './push.ts';

export interface SessionContextType {
  user: SessionUser | null | undefined;
  setUser: (user: SessionUser | null) => void;
  login: (user: SessionUser) => void;
  logout: () => Promise<void>;
  refresh: () => Promise<void>;
  loading: boolean;
}

const SessionContext = createContext<SessionContextType | null>(null);

export function SessionProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<SessionUser | null | undefined>(undefined);

  const fetchMe = async () => {
    try {
      const me = await api<SessionUser>('/api/auth/me');
      setUser(me);
    } catch {
      setUser(null);
    }
  };

  useEffect(() => {
    fetchMe();
  }, []);

  const userId = user?.id;
  useEffect(() => {
    if (userId) void resyncPush(userId);
  }, [userId]);

  const login = (newUser: SessionUser) => {
    setUser(newUser);
  };

  const logout = async () => {
    try {
      await Promise.race([
        disablePush(),
        new Promise((resolve) => setTimeout(resolve, 3000)),
      ]);
    } catch {
      // Best effort
    }
    await api('/api/auth/logout', { method: 'POST' }).catch(() => undefined);
    setUser(null);
  };

  return (
    <SessionContext.Provider
      value={{
        user,
        setUser,
        login,
        logout,
        refresh: fetchMe,
        loading: user === undefined,
      }}
    >
      {children}
    </SessionContext.Provider>
  );
}

export function useSession(): SessionContextType {
  const ctx = useContext(SessionContext);
  if (!ctx) throw new Error('useSession must be used within SessionProvider');
  return ctx;
}
