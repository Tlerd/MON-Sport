import { useEffect, useState } from 'react';

export interface HideOnScrollOptions {
  locked?: boolean;
}

export interface HideOnScrollResult {
  hidden: boolean;
  tabHidden: boolean;
}

export function useHideOnScroll(options: HideOnScrollOptions = {}): HideOnScrollResult {
  const { locked = false } = options;
  const [hidden, setHidden] = useState(false);
  const [tabHidden, setTabHidden] = useState(false);

  useEffect(() => {
    // Under prefers-reduced-motion: reduce, the bars do not slide. They stay shown.
    if (typeof window === 'undefined') return;
    const mediaQuery = window.matchMedia?.('(prefers-reduced-motion: reduce)');
    if (mediaQuery?.matches) {
      setHidden(false);
      setTabHidden(false);
      return;
    }

    let lastScrollY = window.scrollY;

    const handleScroll = () => {
      const currentScrollY = window.scrollY;
      const scrollHeight = document.documentElement?.scrollHeight ?? 0;
      const clientHeight = window.innerHeight ?? 0;
      const isAtEnd = scrollHeight > clientHeight && clientHeight + currentScrollY >= scrollHeight - 4;

      if (locked) {
        // A sheet, menu, or keyboard is open: Top bar frozen, Tab bar hidden
        setTabHidden(true);
        lastScrollY = currentScrollY;
        return;
      }

      if (currentScrollY < 52) {
        // At the top of the page (scrollY < 52): Shown
        setHidden(false);
        setTabHidden(false);
      } else if (isAtEnd) {
        // At the end of the page: Top bar unchanged, Tab bar shown
        setTabHidden(false);
      } else if (currentScrollY - lastScrollY > 8) {
        // Scroll down more than 8px: Slides up / down out of view
        setHidden(true);
        setTabHidden(true);
      } else if (lastScrollY - currentScrollY > 8) {
        // Scroll up more than 8px: Slides back
        setHidden(false);
        setTabHidden(false);
      }

      lastScrollY = currentScrollY;
    };

    if (locked) {
      setTabHidden(true);
    } else {
      handleScroll();
    }

    window.addEventListener('scroll', handleScroll, { passive: true });
    return () => window.removeEventListener('scroll', handleScroll);
  }, [locked]);

  return { hidden, tabHidden };
}
