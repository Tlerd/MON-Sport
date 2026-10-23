import { act, cleanup, render } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ContextBar } from '../components/ContextBar.tsx';
import { Sheet } from '../components/Sheet.tsx';
import { TopBar } from '../components/TopBar.tsx';
import { BarsProvider } from './bars.tsx';

describe('bars: BarsProvider, useBars, and Sheet lock', () => {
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
    cleanup();
    window.scrollY = originalScrollY;
    window.innerHeight = originalInnerHeight;
    vi.restoreAllMocks();
  });

  it('a screen with TopBar and ContextBar inside BarsProvider hides on scroll down > 8px and restores on scroll up', () => {
    window.scrollY = 60;
    const { container } = render(
      <BarsProvider>
        <TopBar title="Sân cầu lông" />
        <ContextBar>
          <span>Bộ lọc</span>
        </ContextBar>
      </BarsProvider>,
    );

    const header = container.querySelector('header');
    const nav = container.querySelector('nav');

    expect(header?.style.transform).toBe('translateY(0)');
    expect(nav?.style.transform).toBe('translateY(0)');

    // Scroll down > 8px
    act(() => {
      window.scrollY = 75; // +15px
      window.dispatchEvent(new Event('scroll'));
    });

    expect(header?.style.transform).toBe('translateY(-100%)');
    expect(nav?.style.transform).toBe('translateY(-52px)');
    expect(nav?.style.paddingTop).toContain('safe-area-inset-top');

    // Scroll up > 8px
    act(() => {
      window.scrollY = 60; // -15px
      window.dispatchEvent(new Event('scroll'));
    });

    expect(header?.style.transform).toBe('translateY(0)');
    expect(nav?.style.transform).toBe('translateY(0)');
  });

  it('an open Sheet keeps the bars as they were while the page scrolls', () => {
    window.scrollY = 60;
    const { container, rerender } = render(
      <BarsProvider>
        <TopBar title="Sân cầu lông" />
        <ContextBar>
          <span>Bộ lọc</span>
        </ContextBar>
        <Sheet open={true} onClose={() => {}} title="Đặt sân">
          <p>Nội dung sheet</p>
        </Sheet>
      </BarsProvider>,
    );

    const header = container.querySelector('header');
    const nav = container.querySelector('nav');

    expect(header?.style.transform).toBe('translateY(0)');
    expect(nav?.style.transform).toBe('translateY(0)');

    // Scroll down > 8px while Sheet is open
    act(() => {
      window.scrollY = 85;
      window.dispatchEvent(new Event('scroll'));
    });

    // Bars remain frozen as they were
    expect(header?.style.transform).toBe('translateY(0)');
    expect(nav?.style.transform).toBe('translateY(0)');

    // Close the sheet
    rerender(
      <BarsProvider>
        <TopBar title="Sân cầu lông" />
        <ContextBar>
          <span>Bộ lọc</span>
        </ContextBar>
        <Sheet open={false} onClose={() => {}} title="Đặt sân">
          <p>Nội dung sheet</p>
        </Sheet>
      </BarsProvider>,
    );

    // Scroll down > 8px after closing sheet
    act(() => {
      window.scrollY = 100;
      window.dispatchEvent(new Event('scroll'));
    });

    expect(header?.style.transform).toBe('translateY(-100%)');
    expect(nav?.style.transform).toBe('translateY(-52px)');
  });
});
