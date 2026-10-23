import {
  bookingPrice,
  minuteOfDayVN,
  type OwnerBookingView,
  type VenueView,
} from '@monsport/shared';
import { Calendar, ChevronDown, Plus, User } from 'lucide-react';
import { type FormEvent, useEffect, useMemo, useRef, useState } from 'react';
import { useOutletContext } from 'react-router';
import { Chip } from '../../components/Chip.tsx';
import { ContextBar } from '../../components/ContextBar.tsx';
import { EmptyState } from '../../components/EmptyState.tsx';
import { Sheet } from '../../components/Sheet.tsx';
import { api, ApiError } from '../../lib/api.ts';
import {
  formatDay,
  formatVnd,
  hhmm,
  shiftDateVN,
  slotAt,
  todayVN,
} from '../../lib/format.ts';
import type { ShellContextType } from '../../lib/shell-context.ts';
import { firstWindow, vnClock, windowsFor, type TimeWindow } from '../../lib/windows.ts';

interface SlotSelection {
  courtId: string;
  courtName: string;
  startMinute: number;
  date: string;
}

export interface OwnerScheduleScreenProps {
  now?: Date | number;
}

export function OwnerScheduleScreen({ now: nowProp }: OwnerScheduleScreenProps = {}) {
  const now = nowProp ?? new Date();
  const clock = useMemo(() => vnClock(now), [now]);
  const { setTitle, setOnBack, setTopBarActions, refreshCounts } =
    useOutletContext<ShellContextType>();

  const [venues, setVenues] = useState<VenueView[]>([]);
  const [selectedVenueId, setSelectedVenueId] = useState<string>('');
  const [selectedDate, setSelectedDate] = useState<string>(() => clock.date);
  const isToday = selectedDate === clock.date;
  const [bookings, setBookings] = useState<OwnerBookingView[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string>('');

  // Phone Booking Sheet state
  const [sheetOpen, setSheetOpen] = useState(false);
  const [selectedSlot, setSelectedSlot] = useState<SlotSelection | null>(null);
  const [duration, setDuration] = useState<number>(60);
  const [customerName, setCustomerName] = useState<string>('');
  const [customerPhone, setCustomerPhone] = useState<string>('');
  const [saving, setSaving] = useState(false);
  const [sheetError, setSheetError] = useState('');

  const today = clock.date;
  const yesterday = shiftDateVN(today, -1);
  const tomorrow = shiftDateVN(today, 1);

  useEffect(() => {
    setTitle('Lịch sân');
    setOnBack(undefined);
  }, [setTitle, setOnBack]);

  // Load venues on mount
  useEffect(() => {
    api<VenueView[]>('/api/owner/venues')
      .then((list) => {
        setVenues(list);
        if (list.length > 0 && !selectedVenueId) {
          setSelectedVenueId(list[0].id);
        }
      })
      .catch((err) => {
        setError(err instanceof ApiError ? err.message : 'Không tải được danh sách sân');
      })
      .finally(() => setLoading(false));
  }, []);

  const selectedVenue = venues.find((v) => v.id === selectedVenueId) || venues[0];

  // Set TopBar actions with venue selector if multiple venues exist
  useEffect(() => {
    if (venues.length > 1) {
      setTopBarActions(
        <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-xs)' }}>
          <select
            value={selectedVenueId}
            onChange={(e) => setSelectedVenueId(e.target.value)}
            aria-label="Chọn đơn vị"
            style={{
              padding: 'var(--space-xs) var(--space-sm)',
              borderRadius: 'var(--radius-full)',
              border: '1px solid var(--color-line)',
              backgroundColor: 'var(--color-surface)',
              color: 'var(--color-ink)',
              font: 'var(--font-label)',
              cursor: 'pointer',
            }}
          >
            {venues.map((v) => (
              <option key={v.id} value={v.id}>
                {v.name}
              </option>
            ))}
          </select>
        </div>,
      );
    } else {
      setTopBarActions(undefined);
    }
    return () => setTopBarActions(undefined);
  }, [venues, selectedVenueId, setTopBarActions]);

  // Load bookings for owner
  const loadBookings = async () => {
    try {
      const [confirmed, pending] = await Promise.all([
        api<OwnerBookingView[]>('/api/owner/bookings?status=CONFIRMED').catch(() => []),
        api<OwnerBookingView[]>('/api/owner/bookings?status=PENDING').catch(() => []),
      ]);
      setBookings([...confirmed, ...pending]);
    } catch {
      // Fallback empty
    }
  };

  useEffect(() => {
    void loadBookings();
  }, [selectedVenueId, selectedDate]);

  // Find court and calculate pricing for phone booking sheet
  const activeCourt = selectedVenue?.courts.find((c) => c.id === selectedSlot?.courtId);
  const calculatedPrice = useMemo(() => {
    if (!activeCourt || !selectedSlot) return null;
    const startIso = slotAt(selectedSlot.date, selectedSlot.startMinute);
    const endIso = slotAt(selectedSlot.date, selectedSlot.startMinute + duration);
    return bookingPrice(
      new Date(startIso),
      new Date(endIso),
      activeCourt.priceNormal,
      activeCourt.pricePeak,
    );
  }, [activeCourt, selectedSlot, duration]);

  const handleOpenPhoneBooking = (courtId: string, courtName: string, minute: number) => {
    setSelectedSlot({
      courtId,
      courtName,
      startMinute: minute,
      date: selectedDate,
    });
    setDuration(60);
    setCustomerName('');
    setCustomerPhone('');
    setSheetError('');
    setSheetOpen(true);
  };

  const handleSavePhoneBooking = async (e?: FormEvent) => {
    if (e) e.preventDefault();
    if (!selectedSlot || saving) return;

    setSheetError('');
    setSaving(true);
    const startAt = slotAt(selectedSlot.date, selectedSlot.startMinute);
    const endAt = slotAt(selectedSlot.date, selectedSlot.startMinute + duration);

    try {
      const newBooking = await api<OwnerBookingView>('/api/owner/bookings', {
        method: 'POST',
        body: JSON.stringify({
          courtId: selectedSlot.courtId,
          startAt,
          endAt,
          ...(customerName.trim() ? { customerName: customerName.trim() } : {}),
          ...(customerPhone.trim() ? { customerPhone: customerPhone.trim() } : {}),
        }),
      });

      setBookings((prev) => [...prev, newBooking]);
      setSheetOpen(false);
      setSelectedSlot(null);
      refreshCounts();
    } catch (err) {
      setSheetError(err instanceof ApiError ? err.message : 'Không lưu được booking');
    } finally {
      setSaving(false);
    }
  };

  // Generate slots for each court (default opensAt: 360, closesAt: 1320)
  const opensAt = selectedVenue?.opensAt ?? 360;
  const closesAt = selectedVenue?.closesAt ?? 1320;
  const slots: number[] = [];
  for (let m = opensAt; m + 60 <= closesAt; m += 60) {
    slots.push(m);
  }

  const windows = useMemo(
    () => (selectedVenue ? windowsFor(selectedVenue.opensAt, selectedVenue.closesAt) : []),
    [selectedVenue],
  );
  const [selectedWindowId, setSelectedWindowId] = useState<string | null>(null);
  const courtRowRefs = useRef<Map<string, HTMLDivElement>>(new Map());

  const scrollToMinute = (minute: number, smooth = true) => {
    const prefersReduced =
      typeof window !== 'undefined' &&
      window.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches;
    const behavior = !smooth || prefersReduced ? 'auto' : 'smooth';

    courtRowRefs.current.forEach((row) => {
      if (!row) return;
      const cell =
        row.querySelector<HTMLElement>(`[data-minute="${minute}"]`) ||
        Array.from(row.querySelectorAll<HTMLElement>('[data-minute]')).find((el) => {
          const m = Number(el.getAttribute('data-minute'));
          return m >= minute;
        });

      if (cell) {
        const offset = cell.offsetLeft;
        row.scrollLeft = offset;
        if (typeof row.scrollTo === 'function') {
          row.scrollTo({ left: offset, behavior });
        }
      }
    });
  };

  useEffect(() => {
    if (!selectedVenue || windows.length === 0) return;
    const initial = firstWindow(windows, selectedDate, now);
    if (initial) {
      setSelectedWindowId(initial.id);
      scrollToMinute(initial.startMinute, false);
    }
  }, [selectedDate, selectedVenue?.id, windows]);

  const handleSelectWindow = (w: TimeWindow) => {
    setSelectedWindowId(w.id);
    scrollToMinute(w.startMinute, true);
  };

  const getPendingCountForWindow = (w: TimeWindow): number => {
    if (!selectedVenue) return 0;
    return bookings.filter((b) => {
      if (b.status !== 'PENDING') return false;
      const bDate = new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Ho_Chi_Minh' }).format(new Date(b.startAt));
      if (bDate !== selectedDate) return false;
      const bStart = minuteOfDayVN(new Date(b.startAt));
      return bStart >= w.startMinute && bStart < w.endMinute;
    }).length;
  };

  return (
    <div>
      {/* Date switcher chips */}
      <ContextBar>
        <Chip
          selected={selectedDate === yesterday}
          onClick={() => setSelectedDate(yesterday)}
        >
          Hôm qua
        </Chip>
        <Chip
          selected={selectedDate === today}
          onClick={() => setSelectedDate(today)}
        >
          Hôm nay
        </Chip>
        <Chip
          selected={selectedDate === tomorrow}
          onClick={() => setSelectedDate(tomorrow)}
        >
          Ngày mai
        </Chip>
      </ContextBar>

      <div
        style={{
          padding: 'var(--space-base)',
          display: 'flex',
          flexDirection: 'column',
          gap: 'var(--space-lg)',
        }}
      >
        {/* Window chips: Sáng, Chiều, Tối */}
        {windows.length > 0 && (
          <div
            style={{
              display: 'flex',
              gap: 'var(--space-sm)',
              overflowX: 'auto',
              paddingBottom: 'var(--space-xs)',
              scrollbarWidth: 'none',
            }}
          >
            {windows.map((w) => {
              const pendingCount = getPendingCountForWindow(w);
              const isSelected = selectedWindowId === w.id;
              return (
                <Chip
                  key={w.id}
                  selected={isSelected}
                  onClick={() => handleSelectWindow(w)}
                >
                  {`${w.label} · ${pendingCount} chờ`}
                </Chip>
              );
            })}
          </div>
        )}
        {error && (
          <div
            role="alert"
            style={{
              padding: 'var(--space-sm) var(--space-base)',
              borderRadius: 'var(--radius-md)',
              backgroundColor: 'var(--color-status-no-bg)',
              color: 'var(--color-status-no)',
              font: 'var(--font-meta)',
            }}
          >
            {error}
          </div>
        )}

        {loading && (
          <p style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)', textAlign: 'center' }}>
            Đang tải lịch sân…
          </p>
        )}

        {!loading && (!selectedVenue || selectedVenue.courts.length === 0) && (
          <EmptyState
            title="Chưa có sân"
            message="Đơn vị chưa có sân nào hoặc chưa cấu hình giờ mở cửa."
          />
        )}

        {/* Legend */}
        <div
          style={{
            display: 'flex',
            gap: 'var(--space-md)',
            font: 'var(--font-meta)',
            color: 'var(--color-ink-muted)',
            flexWrap: 'wrap',
          }}
        >
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--space-xs)' }}>
            <span
              style={{
                width: '12px',
                height: '12px',
                borderRadius: 'var(--radius-sm)',
                backgroundColor: 'var(--color-status-ok-bg)',
                border: '1px solid var(--color-status-ok)',
              }}
            />
            Đã xác nhận
          </span>
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--space-xs)' }}>
            <span
              style={{
                width: '12px',
                height: '12px',
                borderRadius: 'var(--radius-sm)',
                backgroundColor: 'var(--color-status-wait-bg)',
                border: '1px solid var(--color-status-wait)',
              }}
            />
            Chờ xác nhận
          </span>
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--space-xs)' }}>
            <span
              style={{
                width: '12px',
                height: '12px',
                borderRadius: 'var(--radius-sm)',
                backgroundColor: 'var(--color-surface)',
                border: '1px solid var(--color-line)',
              }}
            />
            Trống
          </span>
        </div>

        {/* Court Rows */}
        {selectedVenue?.courts.map((court) => {
          // Filter bookings for this court and date
          const courtBookings = bookings.filter((b) => {
            if (b.courtId !== court.id) return false;
            // Match date in VN timezone
            const bDate = new Intl.DateTimeFormat('en-CA', {
              timeZone: 'Asia/Ho_Chi_Minh',
            }).format(new Date(b.startAt));
            return bDate === selectedDate;
          });

          return (
            <div
              key={court.id}
              style={{
                backgroundColor: 'var(--color-surface)',
                borderRadius: 'var(--radius-lg)',
                padding: 'var(--space-base)',
                border: '1px solid var(--color-line)',
                display: 'flex',
                flexDirection: 'column',
                gap: 'var(--space-sm)',
              }}
            >
              <div
                style={{
                  font: 'var(--font-headline-mobile)',
                  color: 'var(--color-ink)',
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                }}
              >
                <span>{court.name}</span>
                <span
                  style={{
                    font: 'var(--font-meta)',
                    color: 'var(--color-ink-muted)',
                  }}
                >
                  {formatVnd(court.priceNormal)}/h
                </span>
              </div>

              {/* Horizontal Slot Row */}
              <div
                ref={(el) => {
                  if (el) courtRowRefs.current.set(court.id, el);
                  else courtRowRefs.current.delete(court.id);
                }}
                data-court-row={court.id}
                style={{
                  display: 'flex',
                  gap: 'var(--space-sm)',
                  overflowX: 'auto',
                  paddingBottom: 'var(--space-xs)',
                  scrollbarWidth: 'none',
                }}
              >
                {slots.map((minute) => {
                  const slotStartMin = minute;
                  const slotEndMin = minute + 60;

                  // Find overlapping booking
                  const booking = courtBookings.find((b) => {
                    const bStart = minuteOfDayVN(new Date(b.startAt));
                    const dur =
                      (new Date(b.endAt).getTime() - new Date(b.startAt).getTime()) / 60000;
                    const bEnd = bStart + dur;
                    return slotStartMin < bEnd && slotEndMin > bStart;
                  });

                  if (booking) {
                    const isConfirmed = booking.status === 'CONFIRMED';
                    const name =
                      booking.customer?.name || (isConfirmed ? 'Đã đặt' : 'Chờ xác nhận');

                    return (
                      <div
                        key={minute}
                        data-minute={minute}
                        style={{
                          flexShrink: 0,
                          width: '88px',
                          padding: 'var(--space-sm)',
                          borderRadius: 'var(--radius-md)',
                          backgroundColor: isConfirmed
                            ? 'var(--color-status-ok-bg)'
                            : 'var(--color-status-wait-bg)',
                          border: `1px solid ${
                            isConfirmed ? 'var(--color-status-ok)' : 'var(--color-status-wait)'
                          }`,
                          color: isConfirmed
                            ? 'var(--color-status-ok)'
                            : 'var(--color-status-wait)',
                          display: 'flex',
                          flexDirection: 'column',
                          gap: 'var(--space-xs)',
                        }}
                      >
                        <span className="tnum" style={{ font: 'var(--font-label)' }}>
                          {hhmm(minute)}
                        </span>
                        <span
                          style={{
                            font: 'var(--font-meta)',
                            overflow: 'hidden',
                            textOverflow: 'ellipsis',
                            whiteSpace: 'nowrap',
                          }}
                        >
                          {name}
                        </span>
                      </div>
                    );
                  }

                  const isPast = isToday && minute < clock.currentMinute;
                  if (isPast) {
                    return (
                      <div
                        key={minute}
                        data-minute={minute}
                        aria-label={`${court.name} ${hhmm(minute)} đã qua`}
                        style={{
                          flexShrink: 0,
                          width: '88px',
                          padding: 'var(--space-sm)',
                          borderRadius: 'var(--radius-md)',
                          backgroundColor: 'var(--color-canvas)',
                          border: '1px solid var(--color-line)',
                          color: 'var(--color-ink-muted)',
                          display: 'flex',
                          flexDirection: 'column',
                          gap: 'var(--space-xs)',
                          cursor: 'not-allowed',
                          opacity: 0.6,
                        }}
                      >
                        <span className="tnum" style={{ font: 'var(--font-label)', textDecoration: 'line-through' }}>
                          {hhmm(minute)}
                        </span>
                        <span style={{ font: 'var(--font-meta)' }}>đã qua</span>
                      </div>
                    );
                  }

                  // Free slot -> Tap to open Phone Booking Sheet
                  return (
                    <button
                      key={minute}
                      data-minute={minute}
                      type="button"
                      onClick={() => handleOpenPhoneBooking(court.id, court.name, minute)}
                      aria-label={`${court.name} ${hhmm(minute)} trống, bấm để nhập`}
                      style={{
                        flexShrink: 0,
                        width: '88px',
                        padding: 'var(--space-sm)',
                        borderRadius: 'var(--radius-md)',
                        backgroundColor: 'var(--color-canvas)',
                        border: '1px solid var(--color-line)',
                        color: 'var(--color-ink)',
                        display: 'flex',
                        flexDirection: 'column',
                        gap: 'var(--space-xs)',
                        cursor: 'pointer',
                        textAlign: 'left',
                      }}
                    >
                      <span className="tnum" style={{ font: 'var(--font-label)' }}>
                        {hhmm(minute)}
                      </span>
                      <span
                        style={{
                          font: 'var(--font-meta)',
                          color: 'var(--color-ink-muted)',
                        }}
                      >
                        Trống
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>
          );
        })}
      </div>

      {/* Phone Booking Sheet */}
      <Sheet
        open={sheetOpen}
        onClose={() => setSheetOpen(false)}
        title="Booking khách gọi điện"
        primaryAction={{
          label: saving ? 'Đang lưu…' : 'Lưu booking',
          onClick: () => void handleSavePhoneBooking(),
          disabled: saving,
        }}
      >
        <form
          id="phone-booking-form"
          onSubmit={handleSavePhoneBooking}
          style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-base)' }}
        >
          {selectedSlot && (
            <div
              style={{
                backgroundColor: 'var(--color-canvas)',
                padding: 'var(--space-md)',
                borderRadius: 'var(--radius-md)',
                font: 'var(--font-meta)',
                color: 'var(--color-ink-muted)',
                display: 'flex',
                flexDirection: 'column',
                gap: 'var(--space-xs)',
              }}
            >
              <div>
                <strong>{selectedSlot.courtName}</strong> · Ngày {formatDay(slotAt(selectedSlot.date, selectedSlot.startMinute))}
              </div>
              <div className="tnum">
                Bắt đầu lúc <strong>{hhmm(selectedSlot.startMinute)}</strong>
              </div>
            </div>
          )}

          {sheetError && (
            <div
              role="alert"
              style={{
                padding: 'var(--space-sm)',
                borderRadius: 'var(--radius-sm)',
                backgroundColor: 'var(--color-status-no-bg)',
                color: 'var(--color-status-no)',
                font: 'var(--font-meta)',
              }}
            >
              {sheetError}
            </div>
          )}

          {/* Duration Selector */}
          <div>
            <label
              htmlFor="duration-select"
              style={{
                display: 'block',
                font: 'var(--font-label)',
                marginBottom: 'var(--space-xs)',
              }}
            >
              Thời lượng
            </label>
            <select
              id="duration-select"
              value={duration}
              onChange={(e) => setDuration(Number(e.target.value))}
              style={{
                width: '100%',
                padding: 'var(--space-sm)',
                borderRadius: 'var(--radius-sm)',
                border: '1px solid var(--color-line)',
                backgroundColor: 'var(--color-surface)',
                font: 'var(--font-body)',
              }}
            >
              <option value={60}>1 giờ (60 phút)</option>
              <option value={90}>1.5 giờ (90 phút)</option>
              <option value={120}>2 giờ (120 phút)</option>
            </select>
          </div>

          {/* Customer Name */}
          <div>
            <label
              htmlFor="customer-name"
              style={{
                display: 'block',
                font: 'var(--font-label)',
                marginBottom: 'var(--space-xs)',
              }}
            >
              Tên khách (không bắt buộc)
            </label>
            <input
              id="customer-name"
              type="text"
              value={customerName}
              onChange={(e) => setCustomerName(e.target.value)}
              placeholder="VD: Anh Nam"
              maxLength={100}
              style={{
                width: '100%',
                padding: 'var(--space-sm)',
                borderRadius: 'var(--radius-sm)',
                border: '1px solid var(--color-line)',
                backgroundColor: 'var(--color-surface)',
                font: 'var(--font-body)',
              }}
            />
          </div>

          {/* Customer Phone */}
          <div>
            <label
              htmlFor="customer-phone"
              style={{
                display: 'block',
                font: 'var(--font-label)',
                marginBottom: 'var(--space-xs)',
              }}
            >
              Số điện thoại khách (không bắt buộc)
            </label>
            <input
              id="customer-phone"
              type="tel"
              inputMode="numeric"
              value={customerPhone}
              onChange={(e) => setCustomerPhone(e.target.value)}
              placeholder="VD: 0901234567"
              maxLength={20}
              style={{
                width: '100%',
                padding: 'var(--space-sm)',
                borderRadius: 'var(--radius-sm)',
                border: '1px solid var(--color-line)',
                backgroundColor: 'var(--color-surface)',
                font: 'var(--font-body)',
              }}
            />
          </div>

          {/* Price Preview */}
          <div
            style={{
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
              borderTop: '1px solid var(--color-line)',
              paddingTop: 'var(--space-sm)',
            }}
          >
            <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
              Giá dự kiến
            </span>
            <strong
              className="tnum"
              style={{ font: 'var(--font-numeric)', color: 'var(--color-primary)' }}
            >
              {calculatedPrice !== null ? formatVnd(calculatedPrice) : '—'}
            </strong>
          </div>
        </form>
      </Sheet>
    </div>
  );
}
