import { createContext, useContext, useState, type ReactNode } from 'react';
import { useHideOnScroll } from '../hooks/useHideOnScroll.ts';

export interface BarsContextValue {
  hidden: boolean;
  tabHidden: boolean;
  setLocked: (locked: boolean) => void;
}

const defaultBarsContext: BarsContextValue = {
  hidden: false,
  tabHidden: false,
  setLocked: () => {},
};

export const BarsContext = createContext<BarsContextValue>(defaultBarsContext);

export interface BarsProviderProps {
  children: ReactNode;
}

export function BarsProvider({ children }: BarsProviderProps) {
  const [locked, setLocked] = useState(false);
  const { hidden, tabHidden } = useHideOnScroll({ locked });

  return (
    <BarsContext.Provider value={{ hidden, tabHidden, setLocked }}>
      {children}
    </BarsContext.Provider>
  );
}

export function useBars(): BarsContextValue {
  return useContext(BarsContext);
}
