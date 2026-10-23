import { bookingPrice, type Availability, type MatchView, type VenueView } from '@monsport/shared';
import { Calendar, MoreVertical, Phone, Users } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate, useOutletContext, useParams } from 'react-router';
import { ActionBar } from '../../components/ActionBar.tsx';
import { Chip } from '../../components/Chip.tsx';
import { ContextBar } from '../../components/ContextBar.tsx';
import { EmptyState } from '../../components/EmptyState.tsx';
import { Sheet } from '../../components/Sheet.tsx';
import { StatusBadge } from '../../components/StatusBadge.tsx';
import { SportIcon } from '../../components/icons.tsx';
import { api, ApiError } from '../../lib/api.ts';
import { formatDay, formatTime, formatVnd, hhmm } from '../../lib/format.ts';
import { useSession } from '../../lib/session.tsx';
import type { ShellContextType } from '../../lib/shell-context.ts';
import { firstWindow, vnClock, windowsFor, type TimeWindow } from '../../lib/windows.ts';

function getLocalDateString(d: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

function getDayChipLabel(d: Date, idx: number): string {
  if (idx === 0) return 'Hôm nay';
  const dayOfWeek = d.getDay();
  const dowStr = dayOfWeek === 0 ? 'CN' : `T${dayOfWeek + 1}`;
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${dowStr} ${pad(d.getDate())}/${pad(d.getMonth() + 1)}`;
}

export interface VenueDetailScreenProps {
  now?: Date | number;
}

export function VenueDetailScreen({ now: nowProp }: VenueDetailScreenProps = {}) {
  const now = nowProp ?? new Date();
  const clock = useMemo(() => vnClock(now), [now]);
  const { venueId } = useParams<{ venueId: string }>();
  const navigate = useNavigate();
  const { user } = useSession();
  const { setTitle, setOnBack, setTopBarActions, setIsSheetOpen } = useOutletContext<ShellContextType>();

  const [venue, setVenue] = useState<VenueView | null>(null);
  const [loading, setLoading] = useState(true);

  // Date selection
  const days = useMemo(() => {
    const list: Date[] = [];
    const base = new Date(now);
    for (let i = 0; i < 7; i++) {
      const d = new Date(base);
      d.setDate(base.getDate() + i);
      list.push(d);
    }
    return list;
  }, [now]);

  const [selectedDate, setSelectedDate] = useState<string>(() => vnClock(now).date);
  const isToday = selectedDate === clock.date;
  const [availabilityByCourt, setAvailabilityByCourt] = useState<Record<string, Availability['free']>>({});
  const [matches, setMatches] = useState<MatchView[]>([]);

  // Windows and scrolling state
  const windows = useMemo(
    () => (venue ? windowsFor(venue.opensAt, venue.closesAt) : []),
    [venue],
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
    if (!venue || windows.length === 0) return;
    const initial = firstWindow(windows, selectedDate, now);
    if (!initial) return;

    setSelectedWindowId(initial.id);

    if (isToday) {
      const currentMinute = clock.currentMinute;
      const currentHalfHour = Math.floor(currentMinute / 30) * 30;
      let targetMinute = currentHalfHour;
      if (targetMinute < venue.opensAt) {
        targetMinute = venue.opensAt;
      } else if (venue.closesAt - 30 >= venue.opensAt && targetMinute > venue.closesAt - 30) {
        targetMinute = venue.closesAt - 30;
      }
      scrollToMinute(targetMinute, false);
    } else {
      scrollToMinute(initial.startMinute, false);
    }
  }, [selectedDate, venue?.id, windows]);

  const handleSelectWindow = (w: TimeWindow) => {
    setSelectedWindowId(w.id);
    scrollToMinute(w.startMinute, true);
  };

  const handleCourtRowScroll = (e: React.UIEvent<HTMLDivElement>) => {
    const row = e.currentTarget;
    const scrollLeft = row.scrollLeft;
    const cells = row.querySelectorAll<HTMLElement>('[data-minute]');
    let visibleMinute: number | null = null;
    for (let i = 0; i < cells.length; i++) {
      const cell = cells[i];
      const cellWidth = cell.offsetWidth || 64;
      if (cell.offsetLeft + cellWidth > scrollLeft + 4) {
        visibleMinute = Number(cell.getAttribute('data-minute'));
        break;
      }
    }
    if (visibleMinute !== null && windows.length > 0) {
      const matched =
        windows.find((w) => visibleMinute! >= w.startMinute && visibleMinute! < w.endMinute) ??
        windows[windows.length - 1];
      if (matched && matched.id !== selectedWindowId) {
        setSelectedWindowId(matched.id);
      }
    }
  };

  const getFreeHoursForWindow = (w: TimeWindow): number => {
    if (!venue) return 0;
    let freeHalfHours = 0;
    for (const court of venue.courts) {
      for (let m = w.startMinute; m < w.endMinute; m += 30) {
        const isPast = isToday && m < clock.currentMinute;
        if (!isPast && isSlotFree(court.id, m)) {
          freeHalfHours++;
        }
      }
    }
    return freeHalfHours * 0.5;
  };

  // Selected slot state
  const [selectedCourtId, setSelectedCourtId] = useState<string | null>(null);
  const [selectedStartMinute, setSelectedStartMinute] = useState<number | null>(null);

  // Booking sheet state
  const [sheetOpen, setSheetOpen] = useState(false);
  const [durationMinutes, setDurationMinutes] = useState<number>(60);
  const [submitting, setSubmitting] = useState(false);
  const [bookingSuccess, setBookingSuccess] = useState(false);
  const [bookingError, setBookingError] = useState<string | null>(null);

  useEffect(() => {
    setIsSheetOpen(sheetOpen);
  }, [sheetOpen, setIsSheetOpen]);

  useEffect(() => {
    setOnBack(() => () => navigate('/'));
    return () => {
      setTitle(undefined);
      setOnBack(undefined);
      setTopBarActions(undefined);
    };
  }, [navigate, setTitle, setOnBack, setTopBarActions]);

  // Load venue
  useEffect(() => {
    if (!venueId) return;
    api<VenueView[]>('/api/venues')
      .then((venues) => {
        const found = venues.find((v) => v.id === venueId);
        setVenue(found ?? null);
        if (found) {
          setTitle(found.name);
          setTopBarActions(
            <>
              <a
                href={`tel:${found.phone}`}
                aria-label="Gọi chủ sân"
                style={{
                  width: '40px',
                  height: '40px',
                  borderRadius: 'var(--radius-full)',
                  backgroundColor: 'var(--color-canvas)',
                  color: 'var(--color-ink)',
                  display: 'grid',
                  placeItems: 'center',
                  textDecoration: 'none',
                }}
              >
                <Phone size={18} aria-hidden="true" />
              </a>
              <button
                type="button"
                aria-label="Thêm"
                style={{
                  width: '40px',
                  height: '40px',
                  borderRadius: 'var(--radius-full)',
                  border: 'none',
                  backgroundColor: 'var(--color-canvas)',
                  color: 'var(--color-ink)',
                  display: 'grid',
                  placeItems: 'center',
                  cursor: 'pointer',
                }}
              >
                <MoreVertical size={18} aria-hidden="true" />
              </button>
            </>,
          );
        }
        setLoading(false);
      })
      .catch(() => {
        setVenue(null);
        setLoading(false);
      });
  }, [venueId, setTitle, setTopBarActions]);

  // Load availability for all courts in this venue for selected date
  useEffect(() => {
    if (!venue || !selectedDate) return;
    const loadCourtAvailabilities = async () => {
      const results: Record<string, Availability['free']> = {};
      await Promise.all(
        venue.courts.map(async (court) => {
          try {
            const res = await api<Availability>(
              `/api/courts/${court.id}/availability?date=${selectedDate}`,
            );
            results[court.id] = res.free;
          } catch {
            results[court.id] = [];
          }
        }),
      );
      setAvailabilityByCourt(results);
    };
    void loadCourtAvailabilities();

    // Also load open matches for this venue
    api<MatchView[]>(`/api/matches?date=${selectedDate}`)
      .then((res) => {
        setMatches(res.filter((m) => m.venueName === venue.name));
      })
      .catch(() => setMatches([]));
  }, [venue, selectedDate, venueId]);

  if (loading) return null;
  if (!venue) return <EmptyState message="Không tìm thấy đơn vị này." actionLabel="Quay lại" onAction={() => navigate('/')} />;

  const selectedCourt = venue.courts.find((c) => c.id === selectedCourtId);

  // Time slot options
  const opensAt = venue.opensAt;
  const closesAt = venue.closesAt;
  const slotMinutes: number[] = [];
  for (let m = opensAt; m < closesAt; m += 30) {
    slotMinutes.push(m);
  }

  const isSlotFree = (courtId: string, minute: number): boolean => {
    const freeRanges = availabilityByCourt[courtId];
    if (!freeRanges) return false;
    const startIso = new Date(`${selectedDate}T${hhmm(minute)}:00+07:00`).getTime();
    const endIso = new Date(`${selectedDate}T${hhmm(minute + 30)}:00+07:00`).getTime();
    return freeRanges.some((range) => {
      const rStart = new Date(range.startAt).getTime();
      const rEnd = new Date(range.endAt).getTime();
      return rStart <= startIso && endIso <= rEnd;
    });
  };

  const isPeakHour = (minute: number): boolean => minute >= 17 * 60 && minute < 22 * 60;

  // Selected slot details
  const startHhmm = selectedStartMinute !== null ? hhmm(selectedStartMinute) : '';
  const endHhmm = selectedStartMinute !== null ? hhmm(selectedStartMinute + durationMinutes) : '';
  const isSelectedPeak = selectedStartMinute !== null && isPeakHour(selectedStartMinute);
  const slotPrice = selectedCourt
    ? isSelectedPeak
      ? selectedCourt.pricePeak
      : selectedCourt.priceNormal
    : 0;

  const startIsoString =
    selectedStartMinute !== null
      ? new Date(`${selectedDate}T${startHhmm}:00+07:00`).toISOString()
      : '';
  const endIsoString =
    selectedStartMinute !== null
      ? new Date(`${selectedDate}T${endHhmm}:00+07:00`).toISOString()
      : '';

  const calculatedTotalPrice =
    selectedCourt && startIsoString && endIsoString
      ? bookingPrice(
          new Date(startIsoString),
          new Date(endIsoString),
          selectedCourt.priceNormal,
          selectedCourt.pricePeak,
        )
      : slotPrice;

  const handleSlotClick = (courtId: string, minute: number) => {
    const isPast = isToday && minute < clock.currentMinute;
    if (isPast || !isSlotFree(courtId, minute)) return;
    if (selectedCourtId === courtId && selectedStartMinute === minute) {
      setSelectedCourtId(null);
      setSelectedStartMinute(null);
    } else {
      setSelectedCourtId(courtId);
      setSelectedStartMinute(minute);
    }
  };

  const handleOpenSheet = () => {
    if (!user) {
      navigate('/dang-nhap', { state: { from: `/san/${venueId}` } });
      return;
    }
    setBookingError(null);
    setBookingSuccess(false);
    setSheetOpen(true);
  };

  const handleSendBooking = async () => {
    if (!selectedCourtId || selectedStartMinute === null) return;
    setSubmitting(true);
    setBookingError(null);
    try {
      await api('/api/bookings', {
        method: 'POST',
        json: {
          courtId: selectedCourtId,
          startAt: startIsoString,
          endAt: endIsoString,
        },
      });
      setBookingSuccess(true);
      setSubmitting(false);
    } catch (err) {
      setSubmitting(false);
      if (err instanceof ApiError && err.status === 409) {
        setBookingError('Khung giờ này vừa có người đặt');
      } else {
        setBookingError(err instanceof ApiError ? err.message : 'Có lỗi khi gửi yêu cầu');
      }
    }
  };

  return (
    <div>
      {/* Date chips in ContextBar */}
      <ContextBar>
        {days.map((d, idx) => {
          const dateStr = getLocalDateString(d);
          const isSelected = selectedDate === dateStr;
          return (
            <Chip
              key={dateStr}
              selected={isSelected}
              onClick={() => {
                setSelectedDate(dateStr);
                setSelectedCourtId(null);
                setSelectedStartMinute(null);
              }}
            >
              {getDayChipLabel(d, idx)}
            </Chip>
          );
        })}
        <Chip
          selected={false}
          icon={<Calendar size={14} aria-hidden="true" />}
          onClick={() => {
            const pick = prompt('Nhập ngày (YYYY-MM-DD):', selectedDate);
            if (pick && /^\d{4}-\d{2}-\d{2}$/.test(pick)) {
              setSelectedDate(pick);
            }
          }}
        >
          Ngày khác
        </Chip>
      </ContextBar>

      <div style={{ paddingTop: '52px', paddingBottom: '120px' }}>
        {/* Short venue card */}
        <div
          style={{
            backgroundColor: 'var(--color-surface)',
            padding: '14px var(--space-base)',
            marginBottom: 'var(--space-sm)',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)' }}>
            <span
              style={{
                width: '32px',
                height: '32px',
                borderRadius: 'var(--radius-sm)',
                backgroundColor: 'var(--color-status-ok-bg)',
                color: 'var(--color-primary)',
                display: 'grid',
                placeItems: 'center',
                flex: 'none',
              }}
            >
              <SportIcon sport={venue.courts[0]?.sport ?? 'BADMINTON'} style={{ width: '20px', height: '20px' }} />
            </span>
            <div style={{ flex: 1, minWidth: 0 }}>
              <h2 style={{ margin: 0, font: 'var(--font-headline-mobile)', color: 'var(--color-ink)' }}>
                {venue.name}
              </h2>
              <div style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                {venue.address} · {hhmm(venue.opensAt)}–{hhmm(venue.closesAt)}
              </div>
            </div>
          </div>
          <div style={{ display: 'flex', gap: 'var(--space-sm)', marginTop: 'var(--space-sm)' }}>
            <span
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '4px',
                padding: '2px var(--space-sm)',
                borderRadius: 'var(--radius-full)',
                backgroundColor: 'var(--color-status-ok-bg)',
                color: 'var(--color-status-ok)',
                font: 'var(--font-label)',
              }}
            >
              {Math.min(...venue.courts.map((c) => Math.round(c.priceNormal / 1000)))}k/giờ
            </span>
            <span
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '4px',
                padding: '2px var(--space-sm)',
                borderRadius: 'var(--radius-full)',
                backgroundColor: 'var(--color-status-wait-bg)',
                color: 'var(--color-status-wait)',
                font: 'var(--font-label)',
              }}
            >
              {Math.max(...venue.courts.map((c) => Math.round(c.pricePeak / 1000)))}k từ 17:00
            </span>
          </div>
        </div>

        {/* Window chips: Sáng, Chiều, Tối */}
        {windows.length > 0 && (
          <div
            style={{
              display: 'flex',
              gap: 'var(--space-sm)',
              overflowX: 'auto',
              padding: '0 var(--space-base) var(--space-sm)',
              scrollbarWidth: 'none',
            }}
          >
            {windows.map((w) => {
              const freeHours = getFreeHoursForWindow(w);
              const isSelected = selectedWindowId === w.id;
              return (
                <Chip
                  key={w.id}
                  selected={isSelected}
                  onClick={() => handleSelectWindow(w)}
                >
                  {`${w.label} · ${freeHours} giờ trống`}
                </Chip>
              );
            })}
          </div>
        )}

        {/* Court slot grid: one horizontal scroll row per court */}
        <div style={{ backgroundColor: 'var(--color-surface)', marginBottom: 'var(--space-sm)' }}>
          {venue.courts.map((court, cIdx) => {
            return (
              <div
                key={court.id}
                style={{
                  padding: '12px 0 14px',
                  borderTop: cIdx > 0 ? '1px solid var(--color-line)' : 'none',
                }}
              >
                <div
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: 'var(--space-sm)',
                    padding: '0 var(--space-base) var(--space-sm)',
                  }}
                >
                  <b style={{ font: 'var(--font-body-strong)', color: 'var(--color-ink)' }}>
                    {court.name}
                  </b>
                </div>

                <div
                  ref={(el) => {
                    if (el) courtRowRefs.current.set(court.id, el);
                    else courtRowRefs.current.delete(court.id);
                  }}
                  data-court-row={court.id}
                  onScroll={handleCourtRowScroll}
                  style={{
                    display: 'flex',
                    gap: '6px',
                    overflowX: 'auto',
                    padding: '0 var(--space-base)',
                    scrollbarWidth: 'none',
                  }}
                >
                  {slotMinutes.map((minute) => {
                    const isPast = isToday && minute < clock.currentMinute;
                    const free = !isPast && isSlotFree(court.id, minute);
                    const isSelected = selectedCourtId === court.id && selectedStartMinute === minute;
                    const peak = isPeakHour(minute);
                    const price = peak ? court.pricePeak : court.priceNormal;
                    const statusText = isPast ? 'đã qua' : free ? 'trống' : 'đã có người';

                    return (
                      <button
                        key={minute}
                        data-minute={minute}
                        type="button"
                        disabled={!free}
                        onClick={() => handleSlotClick(court.id, minute)}
                        aria-label={`${court.name} ${hhmm(minute)} ${statusText}`}
                        style={{
                          flex: 'none',
                          width: '64px',
                          height: '48px',
                          borderRadius: 'var(--radius-sm)',
                          border: isSelected
                            ? '1px solid var(--color-primary)'
                            : free
                              ? '1px solid var(--color-line)'
                              : '1px solid transparent',
                          backgroundColor: isSelected
                            ? 'var(--color-primary)'
                            : free
                              ? 'var(--color-surface)'
                              : 'var(--color-canvas)',
                          color: isSelected
                            ? 'var(--color-on-primary)'
                            : free
                              ? 'var(--color-ink)'
                              : 'var(--color-ink-muted)',
                          textDecoration: free ? 'none' : 'line-through',
                          display: 'grid',
                          placeItems: 'center',
                          alignContent: 'center',
                          gap: '2px',
                          cursor: free ? 'pointer' : 'not-allowed',
                          position: 'relative',
                          padding: 0,
                        }}
                      >
                        {peak && (
                          <span
                            aria-hidden="true"
                            style={{
                              position: 'absolute',
                              top: 0,
                              left: '8px',
                              right: '8px',
                              height: '3px',
                              borderRadius: '0 0 3px 3px',
                              backgroundColor: 'var(--color-peak)',
                            }}
                          />
                        )}
                        <span style={{ font: 'var(--font-label)', lineHeight: 1 }}>
                          {hhmm(minute)}
                        </span>
                        <small
                          style={{
                            font: 'var(--font-numeric)',
                            fontSize: '11px',
                            color: isSelected
                              ? 'var(--color-on-primary)'
                              : 'var(--color-ink-muted)',
                            lineHeight: 1,
                          }}
                        >
                          {isPast ? 'đã qua' : free ? `${Math.round(price / 1000)}k` : 'hết'}
                        </small>
                      </button>
                    );
                  })}
                </div>
              </div>
            );
          })}
        </div>

        {/* Open matches for this venue */}
        {matches.length > 0 && (
          <div style={{ marginTop: 'var(--space-md)' }}>
            <div
              style={{
                padding: 'var(--space-sm) var(--space-base)',
                font: 'var(--font-headline-mobile)',
                color: 'var(--color-ink)',
              }}
            >
              Trận đang mở ở đây
            </div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)' }}>
              {matches.map((m) => (
                <div
                  key={m.id}
                  style={{
                    backgroundColor: 'var(--color-surface)',
                    padding: '12px var(--space-base)',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 'var(--space-sm)',
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)' }}>
                      <span
                        style={{
                          width: '32px',
                          height: '32px',
                          borderRadius: 'var(--radius-full)',
                          backgroundColor: 'var(--color-status-ok-bg)',
                          color: 'var(--color-primary)',
                          display: 'grid',
                          placeItems: 'center',
                          font: 'var(--font-label)',
                        }}
                      >
                        {m.hostName.charAt(0).toUpperCase()}
                      </span>
                      <div>
                        <b style={{ font: 'var(--font-body-strong)', display: 'block' }}>{m.hostName}</b>
                        <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                          {m.courtName} · {formatTime(m.startAt)}–{formatTime(m.endAt)}
                        </span>
                      </div>
                    </div>
                    <StatusBadge status={m.status} />
                  </div>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                    <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                      {m.joinedCount}/{m.capacity} suất · {Math.round(m.pricePerSlot / 1000)}k/suất
                    </span>
                    <button
                      type="button"
                      onClick={() => navigate(`/phong-cho/${m.id}`)}
                      style={{
                        padding: '6px 12px',
                        borderRadius: 'var(--radius-sm)',
                        border: '1px solid var(--color-primary)',
                        backgroundColor: 'var(--color-surface)',
                        color: 'var(--color-primary)',
                        font: 'var(--font-label)',
                        cursor: 'pointer',
                      }}
                    >
                      Chi tiết
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>

      {/* Floating Action Bar when a slot is selected */}
      <ActionBar
        visible={selectedCourtId !== null && selectedStartMinute !== null}
        title={`${selectedCourt?.name ?? ''} · ${startHhmm}–${endHhmm}`}
        price={`${formatVnd(calculatedTotalPrice)}${isSelectedPeak ? ' · giờ cao điểm' : ''}`}
        actionLabel="Gửi yêu cầu"
        onAction={handleOpenSheet}
      />

      {/* Booking Sheet */}
      <Sheet
        open={sheetOpen}
        onClose={() => setSheetOpen(false)}
        title="Gửi yêu cầu đặt sân"
        primaryAction={
          bookingSuccess
            ? undefined
            : {
                label: submitting ? 'Đang gửi...' : 'Gửi yêu cầu',
                onClick: handleSendBooking,
                disabled: submitting,
              }
        }
      >
        {bookingSuccess ? (
          <div style={{ textAlign: 'center', padding: 'var(--space-md) 0' }}>
            <p style={{ font: 'var(--font-body-strong)', color: 'var(--color-status-ok)', margin: '0 0 var(--space-md)' }}>
              Đã gửi yêu cầu đặt sân thành công!
            </p>
            <button
              type="button"
              onClick={() => {
                setSheetOpen(false);
                navigate('/lich-cua-toi');
              }}
              style={{
                backgroundColor: 'var(--color-primary)',
                color: 'var(--color-on-primary)',
                font: 'var(--font-body-strong)',
                borderRadius: 'var(--radius-sm)',
                padding: '12px var(--space-base)',
                height: '44px',
                border: 'none',
                cursor: 'pointer',
                width: '100%',
              }}
            >
              Xem Lịch của tôi
            </button>
          </div>
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
            <div
              style={{
                backgroundColor: 'var(--color-canvas)',
                padding: 'var(--space-md)',
                borderRadius: 'var(--radius-sm)',
                display: 'grid',
                gridTemplateColumns: 'auto 1fr',
                gap: 'var(--space-xs) var(--space-md)',
                font: 'var(--font-body)',
              }}
            >
              <span style={{ color: 'var(--color-ink-muted)' }}>Đơn vị:</span>
              <b>{venue.name}</b>

              <span style={{ color: 'var(--color-ink-muted)' }}>Sân:</span>
              <b>{selectedCourt?.name}</b>

              <span style={{ color: 'var(--color-ink-muted)' }}>Ngày:</span>
              <b>{formatDay(`${selectedDate}T12:00:00`)}</b>

              <span style={{ color: 'var(--color-ink-muted)' }}>Giờ bắt đầu:</span>
              <b>{startHhmm}</b>

              <span style={{ color: 'var(--color-ink-muted)' }}>Thời lượng:</span>
              <div style={{ display: 'flex', gap: 'var(--space-xs)' }}>
                {[60, 90, 120].map((d) => (
                  <Chip
                    key={d}
                    selected={durationMinutes === d}
                    onClick={() => setDurationMinutes(d)}
                  >
                    {d} phút
                  </Chip>
                ))}
              </div>

              <span style={{ color: 'var(--color-ink-muted)' }}>Tạm tính:</span>
              <b style={{ color: 'var(--color-primary)', font: 'var(--font-numeric)' }}>
                {formatVnd(calculatedTotalPrice)}
              </b>
            </div>

            <p style={{ margin: 0, font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
              Chủ sân xác nhận trước 22:00 hôm nay. Bạn trả tiền tại sân.
            </p>

            {bookingError && (
              <p style={{ margin: 0, font: 'var(--font-meta)', color: 'var(--color-status-no)' }} role="alert">
                {bookingError}
              </p>
            )}
          </div>
        )}
      </Sheet>
    </div>
  );
}
