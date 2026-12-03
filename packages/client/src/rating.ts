import { RATE_WINDOW_DAYS, type MyBookingView, type PlayerReputation } from '@monsport/shared';

export function formatReputation(rep?: PlayerReputation | null): string {
  if (!rep) return 'Chưa có đánh giá';
  const { ratingAvg, ratingCount, noShowCount } = rep;
  if (ratingAvg !== null && ratingCount > 0) {
    const avgStr = ratingAvg.toLocaleString('vi-VN');
    const starPart = `${avgStr} ★ (${ratingCount})`;
    return noShowCount > 0 ? `${starPart} · ${noShowCount} lần vắng` : starPart;
  }
  if (noShowCount > 0) {
    return `Chưa có sao · ${noShowCount} lần vắng`;
  }
  return 'Chưa có đánh giá';
}

export function canRateBooking(booking: MyBookingView, now: Date): boolean {
  if (!booking.match || booking.status !== 'CONFIRMED' || booking.match.status === 'CANCELLED') {
    return false;
  }
  const startAt = new Date(booking.startAt);
  const rateWindowMs = RATE_WINDOW_DAYS * 24 * 60 * 60 * 1000;
  return now.getTime() >= startAt.getTime() && now.getTime() <= startAt.getTime() + rateWindowMs;
}
