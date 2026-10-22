import type { FinancialDashboardView, VenueView } from '@monsport/shared';
import { useEffect, useState } from 'react';
import { useOutletContext } from 'react-router';
import { EmptyState } from '../../components/EmptyState.tsx';
import { api, ApiError } from '../../lib/api.ts';
import { formatVnd, todayVN } from '../../lib/format.ts';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function OwnerRevenueScreen() {
  const { setTitle, setOnBack, setTopBarActions } = useOutletContext<ShellContextType>();

  const [venues, setVenues] = useState<VenueView[]>([]);
  const [selectedVenueId, setSelectedVenueId] = useState<string>('');
  const [data, setData] = useState<FinancialDashboardView | null>(null);
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string>('');

  useEffect(() => {
    setTitle('Doanh thu');
    setOnBack(undefined);
  }, [setTitle, setOnBack]);

  // Load owner's venues
  useEffect(() => {
    api<VenueView[]>('/api/owner/venues')
      .then((list) => {
        setVenues(list);
        if (list.length > 0 && !selectedVenueId) {
          setSelectedVenueId(list[0].id);
        }
      })
      .catch((err) => {
        setError(err instanceof ApiError ? err.message : 'Không tải được danh sách đơn vị');
        setLoading(false);
      });
  }, []);

  // Set TopBar venue switcher if multiple venues exist
  useEffect(() => {
    if (venues.length > 1) {
      setTopBarActions(
        <div style={{ display: 'flex', alignItems: 'center' }}>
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

  // Fetch financial report for week
  useEffect(() => {
    if (!selectedVenueId) return;

    let active = true;
    setLoading(true);
    setError('');
    const today = todayVN();

    api<FinancialDashboardView>(
      `/api/owner/venues/${selectedVenueId}/financials?period=week&date=${today}`,
    )
      .then((res) => {
        if (active) setData(res);
      })
      .catch((err) => {
        if (active) setError(err instanceof ApiError ? err.message : 'Không tải được báo cáo');
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [selectedVenueId]);

  const maxRevenue = Math.max(...(data?.chartData.map((d) => d.revenue) || [1]), 1);

  return (
    <div
      style={{
        padding: 'var(--space-base)',
        display: 'flex',
        flexDirection: 'column',
        gap: 'var(--space-base)',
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

      {loading && !data && (
        <p style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)', textAlign: 'center' }}>
          Đang tải báo cáo doanh thu…
        </p>
      )}

      {!loading && venues.length === 0 && (
        <EmptyState
          title="Chưa có đơn vị"
          message="Bạn chưa có đơn vị nào để xem báo cáo doanh thu."
        />
      )}

      {data && (
        <>
          {/* Main Revenue Card */}
          <section
            style={{
              backgroundColor: 'var(--color-surface)',
              borderRadius: 'var(--radius-lg)',
              padding: 'var(--space-base)',
              border: '1px solid var(--color-line)',
              display: 'flex',
              flexDirection: 'column',
              gap: 'var(--space-xs)',
            }}
          >
            <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
              Doanh thu tuần này
            </span>
            <div
              className="tnum"
              style={{
                font: 'var(--font-title-mobile)',
                color: 'var(--color-primary)',
              }}
            >
              {formatVnd(data.revenue)}
            </div>
            <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
              {data.paidBookings}/{data.totalBookings} booking đã thu tiền
            </span>
          </section>

          {/* Submetrics Grid */}
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 'var(--space-sm)' }}>
            <div
              style={{
                backgroundColor: 'var(--color-surface)',
                borderRadius: 'var(--radius-md)',
                padding: 'var(--space-sm) var(--space-base)',
                border: '1px solid var(--color-line)',
                display: 'flex',
                flexDirection: 'column',
                gap: 'var(--space-xs)',
              }}
            >
              <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                Giờ đã đặt
              </span>
              <strong className="tnum" style={{ font: 'var(--font-headline-mobile)', color: 'var(--color-ink)' }}>
                {data.bookedHours} giờ
              </strong>
              <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                trên {data.openingHours}h mở
              </span>
            </div>

            <div
              style={{
                backgroundColor: 'var(--color-surface)',
                borderRadius: 'var(--radius-md)',
                padding: 'var(--space-sm) var(--space-base)',
                border: '1px solid var(--color-line)',
                display: 'flex',
                flexDirection: 'column',
                gap: 'var(--space-xs)',
              }}
            >
              <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                Tỉ lệ lấp đầy
              </span>
              <strong className="tnum" style={{ font: 'var(--font-headline-mobile)', color: 'var(--color-ink)' }}>
                {(data.occupancyRate * 100).toFixed(0)}%
              </strong>
              <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                {data.bookedHours}h / {data.openingHours}h
              </span>
            </div>
          </div>

          {/* Simple Bar List (No Chart Library) */}
          <section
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
            <h3
              style={{
                margin: 0,
                font: 'var(--font-headline-mobile)',
                color: 'var(--color-ink)',
              }}
            >
              Doanh thu từng ngày
            </h3>

            <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
              {data.chartData.map((item) => {
                const percent = Math.round((item.revenue / maxRevenue) * 100);

                return (
                  <div
                    key={item.label}
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: 'var(--space-sm)',
                    }}
                  >
                    <span
                      style={{
                        width: '64px',
                        font: 'var(--font-label)',
                        color: 'var(--color-ink-muted)',
                        flexShrink: 0,
                      }}
                    >
                      {item.label}
                    </span>

                    {/* Bar track and fill */}
                    <div
                      style={{
                        flex: 1,
                        height: '14px',
                        backgroundColor: 'var(--color-canvas)',
                        borderRadius: 'var(--radius-full)',
                        overflow: 'hidden',
                        display: 'flex',
                      }}
                    >
                      <div
                        style={{
                          width: `${percent}%`,
                          minWidth: item.revenue > 0 ? '4px' : '0px',
                          height: '100%',
                          backgroundColor: 'var(--color-primary)',
                          borderRadius: 'var(--radius-full)',
                          transition: 'width 200ms cubic-bezier(.2,.8,.2,1)',
                        }}
                      />
                    </div>

                    <span
                      className="tnum"
                      style={{
                        width: '85px',
                        textAlign: 'right',
                        font: 'var(--font-numeric)',
                        color: 'var(--color-ink)',
                        flexShrink: 0,
                      }}
                    >
                      {formatVnd(item.revenue)}
                    </span>
                  </div>
                );
              })}
            </div>
          </section>
        </>
      )}
    </div>
  );
}
