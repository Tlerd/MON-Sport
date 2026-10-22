import type { OwnerBookingView, VenueView } from '@monsport/shared';
import { Check, X } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { useOutletContext } from 'react-router';
import { EmptyState } from '../../components/EmptyState.tsx';
import { StatusBadge } from '../../components/StatusBadge.tsx';
import { api, ApiError } from '../../lib/api.ts';
import { formatDay, formatTime, formatTimeLeft, formatVnd } from '../../lib/format.ts';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function OwnerRequestsScreen() {
  const { setTitle, setOnBack, refreshCounts } = useOutletContext<ShellContextType>();

  const [requests, setRequests] = useState<OwnerBookingView[] | null>(null);
  const [venues, setVenues] = useState<VenueView[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [processingId, setProcessingId] = useState<string | null>(null);

  useEffect(() => {
    setTitle('Yêu cầu đặt sân');
    setOnBack(undefined);
  }, [setTitle, setOnBack]);

  const loadData = async () => {
    setLoading(true);
    setError('');
    try {
      const [bookingsData, venuesData] = await Promise.all([
        api<OwnerBookingView[]>('/api/owner/bookings?status=PENDING'),
        api<VenueView[]>('/api/owner/venues').catch(() => [] as VenueView[]),
      ]);
      setRequests(bookingsData.filter((b) => b.status === 'PENDING'));
      setVenues(venuesData);
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'Không tải được danh sách yêu cầu');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadData();
  }, []);

  const courtNameMap = useMemo(() => {
    const map = new Map<string, string>();
    for (const v of venues) {
      for (const c of v.courts) {
        map.set(c.id, venues.length > 1 ? `${v.name} · ${c.name}` : c.name);
      }
    }
    return map;
  }, [venues]);

  const handleDecision = async (id: string, action: 'confirm' | 'reject') => {
    if (processingId) return;
    setProcessingId(id);
    setError('');
    try {
      await api(`/api/owner/bookings/${id}/${action}`, { method: 'POST' });
      setRequests((prev) => prev?.filter((r) => r.id !== id) ?? null);
      refreshCounts();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'Không lưu được quyết định');
    } finally {
      setProcessingId(null);
    }
  };

  return (
    <div
      style={{
        padding: 'var(--space-base)',
        display: 'flex',
        flexDirection: 'column',
        gap: 'var(--space-md)',
      }}
    >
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

      {loading && !requests && (
        <p style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)', textAlign: 'center' }}>
          Đang tải yêu cầu…
        </p>
      )}

      {requests && requests.length === 0 && (
        <EmptyState
          title="Không có yêu cầu nào"
          message="Chưa có yêu cầu đặt sân nào đang chờ bạn xác nhận."
        />
      )}

      {requests && requests.length > 0 && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
          {requests.map((req) => {
            const courtName = courtNameMap.get(req.courtId) || 'Sân';
            const initial = req.customer.name ? req.customer.name.charAt(0).toUpperCase() : 'K';
            const timeLeft = formatTimeLeft(req.confirmDeadline);
            const isProcessing = processingId === req.id;

            return (
              <article
                key={req.id}
                style={{
                  backgroundColor: 'var(--color-surface)',
                  borderRadius: 'var(--radius-lg)',
                  padding: 'var(--space-base)',
                  border: '1px solid var(--color-line)',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 'var(--space-md)',
                }}
              >
                {/* Header row: Avatar, Customer Name, Court & Time, Badge */}
                <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-md)' }}>
                  <span
                    aria-hidden="true"
                    style={{
                      width: '40px',
                      height: '40px',
                      borderRadius: 'var(--radius-full)',
                      backgroundColor: 'var(--color-status-wait-bg)',
                      color: 'var(--color-status-wait)',
                      display: 'grid',
                      placeItems: 'center',
                      font: 'var(--font-headline-mobile)',
                      flexShrink: 0,
                    }}
                  >
                    {initial}
                  </span>

                  <div style={{ flex: 1, minWidth: 0 }}>
                    <div style={{ font: 'var(--font-headline-mobile)', color: 'var(--color-ink)' }}>
                      {req.customer.name || 'Khách đặt sân'}
                    </div>
                    <div
                      className="tnum"
                      style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}
                    >
                      {courtName} · {formatTime(req.startAt)}–{formatTime(req.endAt)}
                    </div>
                  </div>

                  {timeLeft && (
                    <StatusBadge
                      status="WAIT"
                      label={timeLeft}
                      style={{ flexShrink: 0 }}
                    />
                  )}
                </div>

                {/* Meta row: Date and Price */}
                <div
                  style={{
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                    font: 'var(--font-meta)',
                    color: 'var(--color-ink-muted)',
                    borderTop: '1px solid var(--color-line)',
                    paddingTop: 'var(--space-sm)',
                  }}
                >
                  <span>Ngày {formatDay(req.startAt)}</span>
                  <span
                    className="tnum"
                    style={{ font: 'var(--font-numeric)', color: 'var(--color-primary)' }}
                  >
                    {formatVnd(req.priceTotal)}
                  </span>
                </div>

                {/* Actions: Từ chối & Xác nhận */}
                <div style={{ display: 'flex', gap: 'var(--space-sm)' }}>
                  <button
                    type="button"
                    disabled={isProcessing}
                    onClick={() => handleDecision(req.id, 'reject')}
                    style={{
                      flex: 1,
                      padding: 'var(--space-sm) var(--space-base)',
                      borderRadius: 'var(--radius-full)',
                      border: '1px solid var(--color-line)',
                      backgroundColor: 'transparent',
                      color: 'var(--color-status-no)',
                      font: 'var(--font-label)',
                      cursor: isProcessing ? 'not-allowed' : 'pointer',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      gap: 'var(--space-xs)',
                    }}
                  >
                    <X size={16} aria-hidden="true" />
                    Từ chối
                  </button>

                  <button
                    type="button"
                    disabled={isProcessing}
                    onClick={() => handleDecision(req.id, 'confirm')}
                    style={{
                      flex: 1,
                      padding: 'var(--space-sm) var(--space-base)',
                      borderRadius: 'var(--radius-full)',
                      border: 'none',
                      backgroundColor: 'var(--color-primary)',
                      color: 'var(--color-on-primary)',
                      font: 'var(--font-label)',
                      cursor: isProcessing ? 'not-allowed' : 'pointer',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      gap: 'var(--space-xs)',
                    }}
                  >
                    <Check size={16} aria-hidden="true" />
                    Xác nhận
                  </button>
                </div>
              </article>
            );
          })}
        </div>
      )}
    </div>
  );
}
