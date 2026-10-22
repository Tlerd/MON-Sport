import { act, renderHook } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useHideOnScroll } from './useHideOnScroll';

describe('useHideOnScroll', () => {
  const originalScrollY = window.scrollY;
  const originalInnerHeight = window.innerHeight;

  beforeEach(() => {
    Object.defineProperty(window, 'scrollY', { value: 0, writable: true });
    Object.defineProperty(window, 'innerHeight', { value: 800, writable: true });
    Object.defineProperty(document.documentElement, 'scrollHeight', { value: 2000, configurable: true });
    window.matchMedia = vi.fn().mockImplementation((query: string) => ({
      matches: false,
      media: query,
      onchange: null,
      addListener: vi.fn(),
      removeListener: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      dispatchEvent: vi.fn(),
    }));
  });

  afterEach(() => {
    window.scrollY = originalScrollY;
    window.innerHeight = originalInnerHeight;
    vi.restoreAllMocks();
  });

  it('row 1: scroll down more than 8px hides the top bar and tab bar', () => {
    window.scrollY = 60;
    const { result } = renderHook(() => useHideOnScroll());

    act(() => {
      window.scrollY = 75; // +15px (> 8px)
      window.dispatchEvent(new Event('scroll'));
    });

    expect(result.current.hidden).toBe(true);
    expect(result.current.tabHidden).toBe(true);
  });

  it('row 2: scroll up more than 8px shows the top bar and tab bar back', () => {
    window.scrollY = 60;
    const { result } = renderHook(() => useHideOnScroll());

    act(() => {
      window.scrollY = 100;
      window.dispatchEvent(new Event('scroll'));
    });
    expect(result.current.hidden).toBe(true);

    act(() => {
      window.scrollY = 85; // -15px (> 8px up)
      window.dispatchEvent(new Event('scroll'));
    });
    expect(result.current.hidden).toBe(false);
    expect(result.current.tabHidden).toBe(false);
  });

  it('row 3: at the top of the page (scrollY < 52) bars are always shown', () => {
    window.scrollY = 100;
    const { result } = renderHook(() => useHideOnScroll());

    act(() => {
      window.scrollY = 120;
      window.dispatchEvent(new Event('scroll'));
    });
    expect(result.current.hidden).toBe(true);

    act(() => {
      window.scrollY = 30; // < 52
      window.dispatchEvent(new Event('scroll'));
    });
    expect(result.current.hidden).toBe(false);
    expect(result.current.tabHidden).toBe(false);
  });

  it('row 4: at the end of the page top bar is unchanged and tab bar is shown', () => {
    window.scrollY = 100;
    const { result } = renderHook(() => useHideOnScroll());

    act(() => {
      window.scrollY = 150;
      window.dispatchEvent(new Event('scroll'));
    });
    expect(result.current.hidden).toBe(true);

    act(() => {
      // scrollHeight = 2000, innerHeight = 800, so scrollY = 1200 is end
      window.scrollY = 1200;
      window.dispatchEvent(new Event('scroll'));
    });
    // Top bar unchanged
    expect(result.current.hidden).toBe(true);
    // Tab bar shown
    expect(result.current.tabHidden).toBe(false);
  });

  it('row 5: when a sheet is open (locked) top bar is frozen and tab bar is hidden', () => {
    window.scrollY = 100;
    const { result, rerender } = renderHook(({ locked }) => useHideOnScroll({ locked }), {
      initialProps: { locked: false },
    });

    act(() => {
      window.scrollY = 80;
      window.dispatchEvent(new Event('scroll'));
    });
    expect(result.current.hidden).toBe(false);

    rerender({ locked: true });
    expect(result.current.tabHidden).toBe(true);

    act(() => {
      window.scrollY = 120; // scroll down while locked
      window.dispatchEvent(new Event('scroll'));
    });
    // Frozen top bar
    expect(result.current.hidden).toBe(false);
    expect(result.current.tabHidden).toBe(true);
  });

  it('never hides under prefers-reduced-motion: reduce', () => {
    window.matchMedia = vi.fn().mockImplementation((query: string) => ({
      matches: query.includes('prefers-reduced-motion'),
      media: query,
      onchange: null,
      addListener: vi.fn(),
      removeListener: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      dispatchEvent: vi.fn(),
    }));

    window.scrollY = 100;
    const { result } = renderHook(() => useHideOnScroll());

    act(() => {
      window.scrollY = 200;
      window.dispatchEvent(new Event('scroll'));
    });

    expect(result.current.hidden).toBe(false);
    expect(result.current.tabHidden).toBe(false);
  });
});
