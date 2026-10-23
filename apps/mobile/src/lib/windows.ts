export interface TimeWindow {
  id: 'sang' | 'chieu' | 'toi';
  name: string; // 'Sáng' | 'Chiều' | 'Tối'
  startMinute: number;
  endMinute: number;
  label: string; // e.g. "Sáng 06–12", "Chiều 12–17", "Tối 17–23"
}

export function formatHour(minute: number): string {
  const h = Math.floor(minute / 60);
  const m = minute % 60;
  const hStr = String(h).padStart(2, '0');
  if (m === 0) return hStr;
  return `${hStr}:${String(m).padStart(2, '0')}`;
}

export const BASE_WINDOWS: Array<{ id: 'sang' | 'chieu' | 'toi'; name: string; start: number; end: number }> = [
  { id: 'sang', name: 'Sáng', start: 6 * 60, end: 12 * 60 },
  { id: 'chieu', name: 'Chiều', start: 12 * 60, end: 17 * 60 },
  { id: 'toi', name: 'Tối', start: 17 * 60, end: 23 * 60 },
];

/**
 * Split the day into three windows, cut to the opening hours of the venue:
 * Sáng (opening to 12:00), Chiều (12:00 to 17:00), Tối (17:00 to closing).
 */
export function windowsFor(opensAt: number, closesAt: number): TimeWindow[] {
  const result: TimeWindow[] = [];

  for (const base of BASE_WINDOWS) {
    const start = Math.max(opensAt, base.start);
    const end = Math.min(closesAt, base.end);
    if (start < end) {
      result.push({
        id: base.id,
        name: base.name,
        startMinute: start,
        endMinute: end,
        label: `${base.name} ${formatHour(start)}–${formatHour(end)}`,
      });
    }
  }

  return result;
}

/**
 * Returns current date (YYYY-MM-DD) and currentMinute in Asia/Ho_Chi_Minh (UTC+7).
 */
export function vnClock(now: Date | number = new Date()): {
  date: string;
  hour: number;
  minute: number;
  currentMinute: number;
} {
  const d = typeof now === 'number' ? new Date(now) : now;
  const formatter = new Intl.DateTimeFormat('en-CA', {
    timeZone: 'Asia/Ho_Chi_Minh',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hourCycle: 'h23',
  });
  const parts = formatter.formatToParts(d);
  let year = '1970';
  let month = '01';
  let day = '01';
  let hour = 0;
  let minute = 0;
  for (const part of parts) {
    if (part.type === 'year') year = part.value;
    else if (part.type === 'month') month = part.value;
    else if (part.type === 'day') day = part.value;
    else if (part.type === 'hour') hour = parseInt(part.value, 10);
    else if (part.type === 'minute') minute = parseInt(part.value, 10);
  }
  const date = `${year}-${month}-${day}`;
  const currentMinute = hour * 60 + minute;
  return { date, hour, minute, currentMinute };
}

/**
 * The first window shown: for today, the window that holds the current time.
 * For another day, Tối.
 */
export function firstWindow(
  windows: TimeWindow[],
  date: string,
  now: Date | number = new Date(),
): TimeWindow | undefined {
  if (windows.length === 0) return undefined;

  const clock = vnClock(now);
  const isToday = date === clock.date;

  if (isToday) {
    const cur = clock.currentMinute;
    // Find window holding current time
    const matched = windows.find((w) => cur >= w.startMinute && cur < w.endMinute);
    if (matched) return matched;
    // If before opening
    if (cur < windows[0].startMinute) return windows[0];
    // If after closing, return last
    return windows[windows.length - 1];
  }

  // Another day: Tối
  const toi = windows.find((w) => w.id === 'toi');
  if (toi) return toi;

  // Fallback to last window if no Tối
  return windows[windows.length - 1];
}
