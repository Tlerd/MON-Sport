import { describe, expect, it } from 'vitest';
import { firstWindow, vnClock, windowsFor } from './windows';

describe('windows', () => {
  it('the three windows cut to 06:00–23:00', () => {
    const windows = windowsFor(6 * 60, 23 * 60);
    expect(windows).toHaveLength(3);
    expect(windows[0]).toEqual({
      id: 'sang',
      name: 'Sáng',
      startMinute: 360,
      endMinute: 720,
      label: 'Sáng 06–12',
    });
    expect(windows[1]).toEqual({
      id: 'chieu',
      name: 'Chiều',
      startMinute: 720,
      endMinute: 1020,
      label: 'Chiều 12–17',
    });
    expect(windows[2]).toEqual({
      id: 'toi',
      name: 'Tối',
      startMinute: 1020,
      endMinute: 1380,
      label: 'Tối 17–23',
    });
  });

  it('today at 14:10 gives Chiều', () => {
    const windows = windowsFor(6 * 60, 23 * 60);
    const nowAt1410 = new Date('2026-10-23T14:10:00+07:00');
    const clock = vnClock(nowAt1410);
    expect(clock.date).toBe('2026-10-23');
    expect(clock.currentMinute).toBe(14 * 60 + 10);

    const win = firstWindow(windows, '2026-10-23', nowAt1410);
    expect(win?.id).toBe('chieu');
    expect(win?.name).toBe('Chiều');
  });

  it('another day gives Tối', () => {
    const windows = windowsFor(6 * 60, 23 * 60);
    const nowAt1410 = new Date('2026-10-23T14:10:00+07:00');
    // Tomorrow
    const win = firstWindow(windows, '2026-10-24', nowAt1410);
    expect(win?.id).toBe('toi');
    expect(win?.name).toBe('Tối');
  });

  it('a venue open 06:00–08:00 gives one window', () => {
    const oneWindow = windowsFor(6 * 60, 8 * 60);
    expect(oneWindow).toHaveLength(1);
    expect(oneWindow[0]).toEqual({
      id: 'sang',
      name: 'Sáng',
      startMinute: 360,
      endMinute: 480,
      label: 'Sáng 06–08',
    });
  });
});
