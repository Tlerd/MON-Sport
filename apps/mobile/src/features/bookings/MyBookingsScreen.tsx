import { CALL_OWNER_MESSAGE, type MatchView, type MyBookingView, userCancelDecision } from '@monsport/shared';
import { useCallback, useEffect, useState, type FormEvent } from 'react';
import { useNavigate, useOutletContext } from 'react-router';
import { Chip } from '../../components/Chip.tsx';
import { EmptyState } from '../../components/EmptyState.tsx';
import { Sheet } from '../../components/Sheet.tsx';
import { StatusBadge } from '../../components/StatusBadge.tsx';
import { api, ApiError } from '../../lib/api.ts';
import { formatDay, formatSlot, formatTime, formatVnd } from '../../lib/format.ts';
import { useSession } from '../../lib/session.tsx';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function MyBookingsScreen() {
  const navigate = useNavigate();
  const { user } = useSession();
  const { setTitle, setOnBack, setIsSheetOpen } = useOutletContext<ShellContextType>();

  const [tab, setTab] = useState<'UPCOMING' | 'JOINED' | 'HISTORY'>('UPCOMING');
  const [bookings, setBookings] = useState<MyBookingView[] | null>(null);
  const [joinedMatches, setJoinedMatches] = useState<MatchView[] | null>(null);
  const [loading, setLoading] = useState(true);
  const [actionError, setActionError] = useState('');

  // Cancel state
  const [cancellingBookingId, setCancellingBookingId] = useState<string | null>(null);
  const [cancelWarning, setCancelWarning] = useState<string | null>(null);
  const [cancelBusy, setCancelBusy] = useState(false);

  // Open match sheet state
  const [openMatchBooking, setOpenMatchBooking] = useState<MyBookingView | null>(null);
  const [capacity, setCapacity] = useState('4');
  const [pricePerSlot, setPricePerSlot] = useState('50000');
  const [matchBusy, setMatchBusy] = useState(false);
  const [matchError, setMatchError] = useState('');

  useEffect(() => {
    setIsSheetOpen(openMatchBooking !== null || cancellingBookingId !== null);
  }, [openMatchBooking, cancellingBookingId, setIsSheetOpen]);

  useEffect(() => {
    setTitle('Lịch của tôi');
    setOnBack(undefined);
  }, [setTitle, setOnBack]);

  const loadData = useCallback(async () => {
    if (!user) return;
    try {
      const [bRes, mRes] = await Promise.all([
        api<MyBookingView[]>('/api/bookings/mine').catch(() => []),
        api<MatchView[]>('/api/matches/joined').catch(() => []),
      ]);
      setBookings(bRes);
      setJoinedMatches(mRes);
    } catch {
      setBookings([]);
      setJoinedMatches([]);
    } finally {
      setLoading(false);
    }
  }, [user]);

  useEffect(() => {
    void loadData();
  }, [loadData]);

  if (!user) {
    return (
      <EmptyState
        message="Vui lòng đăng nhập để xem lịch của bạn."
        actionLabel="Đăng nhập"
        onAction={() => navigate('/dang-nhap', { state: { from: '/lich-cua-toi' } })}
      />
    );
  }

  // Filter bookings
  const now = Date.now();
  const upcomingBookings = (bookings ?? []).filter((b) => {
    const isFuture = new Date(b.endAt).getTime() > now;
    const isPendingOrConfirmed = b.status === 'PENDING' || b.status === 'CONFIRMED';
    return isFuture && isPendingOrConfirmed;
  });

  const historyBookings = (bookings ?? []).filter((b) => {
    const isPast = new Date(b.endAt).getTime() <= now;
    const isDoneOrCancelled = b.status === 'CANCELLED' || b.status === 'REJECTED' || b.status === 'EXPIRED';
    return isPast || isDoneOrCancelled;
  });

  const handleAskCancel = (booking: MyBookingView) => {
    setActionError('');
    setCancelWarning(null);
    const decision = userCancelDecision(
      { status: booking.status, startAt: new Date(booking.startAt) },
      new Date(),
    );
    if (decision === 'CALL_OWNER') {
      setCancelWarning(CALL_OWNER_MESSAGE);
      setCancellingBookingId(booking.id);
      return;
    }
    if (decision === 'NONE') {
      return;
    }
    setCancellingBookingId(booking.id);
  };

  const handleConfirmCancel = async () => {
    if (!cancellingBookingId) return;
    setCancelBusy(true);
    setActionError('');
    try {
      await api(`/api/bookings/${cancellingBookingId}/cancel`, { method: 'POST' });
      setCancellingBookingId(null);
      await loadData();
    } catch (err) {
      setActionError(err instanceof ApiError ? err.message : 'Không hủy được booking');
    } finally {
      setCancelBusy(false);
    }
  };

  const handleStartOpenMatch = (b: MyBookingView) => {
    setOpenMatchBooking(b);
    setCapacity('4');
    setPricePerSlot('50000');
    setMatchError('');
  };

  const handleSubmitOpenMatch = async (e: FormEvent) => {
    e.preventDefault();
    if (!openMatchBooking || matchBusy) return;
    setMatchBusy(true);
    setMatchError('');
    try {
      await api('/api/matches', {
        method: 'POST',
        json: {
          bookingId: openMatchBooking.id,
          capacity: Number(capacity),
          pricePerSlot: Number(pricePerSlot),
        },
      });
      setOpenMatchBooking(null);
      await loadData();
    } catch (err) {
      setMatchError(err instanceof ApiError ? err.message : 'Không mở được trận');
    } finally {
      setMatchBusy(false);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column' }}>
      {/* Sub-tabs: Sắp tới · Trận đã vào · Lịch sử */}
      <div
        style={{
          display: 'flex',
          gap: 'var(--space-xs)',
          padding: 'var(--space-sm) var(--space-base)',
          backgroundColor: 'var(--color-surface)',
          borderBottom: '1px solid var(--color-line)',
        }}
      >
        <Chip selected={tab === 'UPCOMING'} onClick={() => setTab('UPCOMING')}>
          Sắp tới ({upcomingBookings.length})
        </Chip>
        <Chip selected={tab === 'JOINED'} onClick={() => setTab('JOINED')}>
          Trận đã vào ({(joinedMatches ?? []).length})
        </Chip>
        <Chip selected={tab === 'HISTORY'} onClick={() => setTab('HISTORY')}>
          Lịch sử ({historyBookings.length})
        </Chip>
      </div>

      <div style={{ padding: 'var(--space-sm) var(--space-base)', paddingBottom: '32px' }}>
        {actionError && (
          <div
            role="alert"
            style={{
              padding: 'var(--space-sm) var(--space-base)',
              backgroundColor: 'var(--color-status-no-bg)',
              color: 'var(--color-status-no)',
              font: 'var(--font-meta)',
              borderRadius: 'var(--radius-sm)',
              marginBottom: 'var(--space-sm)',
            }}
          >
            {actionError}
          </div>
        )}

        {loading ? null : tab === 'UPCOMING' ? (
          upcomingBookings.length === 0 ? (
            <EmptyState
              message="Chưa có booking nào sắp tới."
              actionLabel="Đặt sân ngay"
              onAction={() => navigate('/')}
            />
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)' }}>
              {upcomingBookings.map((b) => (
                <div
                  key={b.id}
                  style={{
                    backgroundColor: 'var(--color-surface)',
                    padding: 'var(--space-base)',
                    borderRadius: 'var(--radius-md)',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 'var(--space-sm)',
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                    <div>
                      <b style={{ font: 'var(--font-body-strong)', color: 'var(--color-ink)', display: 'block' }}>
                        {b.venueName} · {b.courtName}
                      </b>
                      <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                        {formatSlot(b.startAt, b.endAt)}
                      </span>
                    </div>
                    <StatusBadge status={b.status} />
                  </div>

                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', borderTop: '1px solid var(--color-line)', paddingTop: 'var(--space-sm)' }}>
                    <span style={{ font: 'var(--font-numeric)', color: 'var(--color-primary)', fontWeight: 600 }}>
                      {formatVnd(b.priceTotal)}
                    </span>

                    <div style={{ display: 'flex', gap: 'var(--space-xs)' }}>
                      {!b.match && (
                        <button
                          type="button"
                          onClick={() => handleStartOpenMatch(b)}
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
                          Mở trận
                        </button>
                      )}
                      <button
                        type="button"
                        onClick={() => handleAskCancel(b)}
                        style={{
                          padding: '6px 12px',
                          borderRadius: 'var(--radius-sm)',
                          border: '1px solid var(--color-line)',
                          backgroundColor: 'var(--color-canvas)',
                          color: 'var(--color-ink-muted)',
                          font: 'var(--font-label)',
                          cursor: 'pointer',
                        }}
                      >
                        Hủy
                      </button>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )
        ) : tab === 'JOINED' ? (
          (joinedMatches ?? []).length === 0 ? (
            <EmptyState
              message="Bạn chưa vào trận nào."
              actionLabel="Xem phòng chờ"
              onAction={() => navigate('/phong-cho')}
            />
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)' }}>
              {(joinedMatches ?? []).map((m) => (
                <div
                  key={m.id}
                  onClick={() => navigate(`/phong-cho/${m.id}`)}
                  role="button"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') navigate(`/phong-cho/${m.id}`);
                  }}
                  style={{
                    backgroundColor: 'var(--color-surface)',
                    padding: 'var(--space-base)',
                    borderRadius: 'var(--radius-md)',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 'var(--space-xs)',
                    cursor: 'pointer',
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                    <b style={{ font: 'var(--font-body-strong)', color: 'var(--color-ink)' }}>
                      {m.venueName} · {m.courtName}
                    </b>
                    <StatusBadge status={m.status} />
                  </div>
                  <div style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                    Ngày {formatDay(m.startAt)} · {formatTime(m.startAt)}–{formatTime(m.endAt)}
                  </div>
                  <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginTop: 'var(--space-xs)' }}>
                    <span style={{ font: 'var(--font-numeric)', color: 'var(--color-ink-muted)', fontSize: '13px' }}>
                      {m.joinedCount}/{m.capacity} suất
                    </span>
                    <span style={{ font: 'var(--font-numeric)', color: 'var(--color-primary)', fontWeight: 600 }}>
                      {formatVnd(m.pricePerSlot)}/suất
                    </span>
                  </div>
                </div>
              ))}
            </div>
          )
        ) : (
          historyBookings.length === 0 ? (
            <EmptyState message="Chưa có lịch sử booking nào." />
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)' }}>
              {historyBookings.map((b) => (
                <div
                  key={b.id}
                  style={{
                    backgroundColor: 'var(--color-surface)',
                    padding: 'var(--space-base)',
                    borderRadius: 'var(--radius-md)',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 'var(--space-xs)',
                    opacity: 0.85,
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                    <b style={{ font: 'var(--font-body-strong)', color: 'var(--color-ink)' }}>
                      {b.venueName} · {b.courtName}
                    </b>
                    <StatusBadge status={b.status} />
                  </div>
                  <div style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                    {formatSlot(b.startAt, b.endAt)}
                  </div>
                  <div style={{ font: 'var(--font-numeric)', color: 'var(--color-ink-muted)', marginTop: 'var(--space-xs)' }}>
                    {formatVnd(b.priceTotal)}
                  </div>
                </div>
              ))}
            </div>
          )
        )}
      </div>

      {/* Cancel Confirmation / Warning Sheet */}
      <Sheet
        open={cancellingBookingId !== null}
        onClose={() => setCancellingBookingId(null)}
        title="Hủy đặt sân"
        primaryAction={
          cancelWarning
            ? {
                label: 'Đã hiểu',
                onClick: () => setCancellingBookingId(null),
              }
            : {
                label: cancelBusy ? 'Đang hủy...' : 'Xác nhận hủy',
                onClick: handleConfirmCancel,
                disabled: cancelBusy,
              }
        }
      >
        {cancelWarning ? (
          <p style={{ font: 'var(--font-body)', color: 'var(--color-status-wait)', margin: 0 }}>
            {cancelWarning}
          </p>
        ) : (
          <p style={{ font: 'var(--font-body)', color: 'var(--color-ink)', margin: 0 }}>
            Bạn có chắc chắn muốn hủy yêu cầu đặt sân này không?
          </p>
        )}
      </Sheet>

      {/* Open Match Sheet */}
      <Sheet
        open={openMatchBooking !== null}
        onClose={() => setOpenMatchBooking(null)}
        title="Mở trận giao lưu"
        primaryAction={{
          label: matchBusy ? 'Đang mở trận...' : 'Mở trận',
          onClick: () => handleSubmitOpenMatch({ preventDefault: () => {} } as FormEvent),
          disabled: matchBusy,
        }}
      >
        <form onSubmit={handleSubmitOpenMatch} style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
          {matchError && (
            <p style={{ color: 'var(--color-status-no)', font: 'var(--font-meta)', margin: 0 }} role="alert">
              {matchError}
            </p>
          )}

          <div>
            <label style={{ font: 'var(--font-label)', display: 'block', marginBottom: 'var(--space-xs)' }}>
              Số người chơi tối đa
            </label>
            <input
              type="number"
              min={2}
              max={20}
              value={capacity}
              onChange={(e) => setCapacity(e.target.value)}
              required
              style={{
                width: '100%',
                height: '44px',
                borderRadius: 'var(--radius-sm)',
                border: '1px solid var(--color-line)',
                padding: '0 var(--space-md)',
                font: 'var(--font-body)',
              }}
            />
          </div>

          <div>
            <label style={{ font: 'var(--font-label)', display: 'block', marginBottom: 'var(--space-xs)' }}>
              Giá mỗi suất (VNĐ)
            </label>
            <input
              type="number"
              step={5000}
              min={0}
              value={pricePerSlot}
              onChange={(e) => setPricePerSlot(e.target.value)}
              required
              style={{
                width: '100%',
                height: '44px',
                borderRadius: 'var(--radius-sm)',
                border: '1px solid var(--color-line)',
                padding: '0 var(--space-md)',
                font: 'var(--font-body)',
              }}
            />
          </div>
        </form>
      </Sheet>
    </div>
  );
}
