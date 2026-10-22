// moves to packages/client (ADR 0006)
// Display in Asia/Ho_Chi_Minh (BR-27), money in whole VND (BR-25).
const time = new Intl.DateTimeFormat('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh', hour: '2-digit', minute: '2-digit', hour12: false });
const day = new Intl.DateTimeFormat('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh', day: '2-digit', month: '2-digit', year: 'numeric' });

export const formatVnd = (amount: number) => `${amount.toLocaleString('vi-VN')}đ`;
export const formatTime = (iso: string) => time.format(new Date(iso));
export const formatDay = (iso: string) => day.format(new Date(iso));
export const formatSlot = (startAt: string, endAt: string) => `${formatTime(startAt)}–${formatTime(endAt)} ngày ${formatDay(startAt)}`;

/** Opening hours sit on the 30-minute grid, from 00:00 to 24:00 (data dictionary, Venue.opensAt). */
export const HALF_HOURS = Array.from({ length: 49 }, (_, i) => i * 30);

/** "HH:mm" for minutes since 00:00. */
export const hhmm = (minute: number) => `${String(Math.floor(minute / 60)).padStart(2, '0')}:${String(minute % 60).padStart(2, '0')}`;

/** "YYYY-MM-DD" of today in Asia/Ho_Chi_Minh (BR-27). */
export const todayVN = () => new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Ho_Chi_Minh' }).format(new Date());

/** Add or subtract days to a "YYYY-MM-DD" date in Asia/Ho_Chi_Minh. */
export function shiftDateVN(dateStr: string, days: number): string {
  const d = new Date(`${dateStr}T12:00:00+07:00`);
  d.setDate(d.getDate() + days);
  return new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Ho_Chi_Minh' }).format(d);
}

/** Formats an ISO string from date "YYYY-MM-DD" and minute of day. */
export function slotAt(dateStr: string, minute: number): string {
  const h = Math.floor(minute / 60);
  const m = minute % 60;
  return new Date(`${dateStr}T${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:00+07:00`).toISOString();
}

/** Computes time left countdown text matching mockup (e.g. "1 giờ 40", "55 phút", "Hết hạn"). */
export function formatTimeLeft(deadline: string | null, now = Date.now()): string {
  if (!deadline) return '';
  const diff = new Date(deadline).getTime() - now;
  if (diff <= 0) return 'Hết hạn';
  const totalMins = Math.floor(diff / 60000);
  const hours = Math.floor(totalMins / 60);
  const mins = totalMins % 60;
  if (hours > 0) {
    return mins > 0 ? `${hours} giờ ${mins}` : `${hours} giờ`;
  }
  return `${mins} phút`;
}
