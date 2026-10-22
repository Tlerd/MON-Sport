import type { ReactNode } from 'react';

export interface ShellContextType {
  setTitle: (title: string | undefined) => void;
  setOnBack: (onBack: (() => void) | undefined) => void;
  setTopBarActions: (actions: ReactNode) => void;
  setIsSheetOpen: (open: boolean) => void;
  unreadNotifications: number;
  pendingRequests: number;
  refreshCounts: () => void;
}
