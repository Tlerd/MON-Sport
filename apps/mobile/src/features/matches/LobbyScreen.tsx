import type { MatchView, Sport } from '@monsport/shared';
import { Calendar, Plus, Users } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useNavigate, useOutletContext } from 'react-router';
import { Chip } from '../../components/Chip.tsx';
import { ContextBar } from '../../components/ContextBar.tsx';
import { EmptyState } from '../../components/EmptyState.tsx';
import { StatusBadge } from '../../components/StatusBadge.tsx';
import { IconBadminton, IconFootball, SportIcon } from '../../components/icons.tsx';
import { api, ApiError } from '../../lib/api.ts';
import { formatDay, formatTime, formatVnd } from '../../lib/format.ts';
import { useSession } from '../../lib/session.tsx';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function LobbyScreen() {
  const navigate = useNavigate();
  const { user } = useSession();
  const { setTitle, setOnBack, setTopBarActions } = useOutletContext<ShellContextType>();

  const [matches, setMatches] = useState<MatchView[] | null>(null);
  const [selectedSport, setSelectedSport] = useState<string>('ALL');
  const [selectedDate, setSelectedDate] = useState<string>('');
  const [error, setError] = useState('');
  const [streamTick, setStreamTick] = useState(0);
  const [joiningId, setJoiningId] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string>('');

  useEffect(() => {
    setTitle(undefined); // Logo monsport
    setOnBack(undefined);
    setTopBarActions(
      <button
        type="button"
        onClick={() => navigate('/lich-cua-toi')}
        aria-label="Mở trận"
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
        <Plus size={20} aria-hidden="true" />
      </button>,
    );
    return () => setTopBarActions(undefined);
  }, [navigate, setTitle, setOnBack, setTopBarActions]);

  // Listen to SSE /api/matches/stream
  useEffect(() => {
    if (typeof EventSource === 'undefined') return;
    const es = new EventSource('/api/matches/stream');
    es.addEventListener('match', () => {
      setStreamTick((t) => t + 1);
    });
    return () => {
      es.close();
    };
  }, []);

  useEffect(() => {
    let current = true;
    setError('');
    const params = new URLSearchParams();
    if (selectedSport && selectedSport !== 'ALL') params.set('sport', selectedSport);
    if (selectedDate) params.set('date', selectedDate);
    const qs = params.toString();
    const url = qs ? `/api/matches?${qs}` : '/api/matches';

    api<MatchView[]>(url)
      .then((rows) => {
        if (current) setMatches(rows);
      })
      .catch(() => {
        if (!current) return;
        setMatches([]);
        setError('Không tải được danh sách phòng chờ');
      });

    return () => {
      current = false;
    };
  }, [selectedSport, selectedDate, streamTick]);

  const handleJoin = async (m: MatchView) => {
    if (!user) {
      navigate('/dang-nhap', { state: { from: '/phong-cho' } });
      return;
    }
    setJoiningId(m.id);
    setActionError('');
    try {
      await api(`/api/matches/${m.id}/join`, { method: 'POST' });
      setStreamTick((t) => t + 1);
      navigate(`/phong-cho/${m.id}`);
    } catch (err) {
      setActionError(err instanceof ApiError ? err.message : 'Không vào trận được');
    } finally {
      setJoiningId(null);
    }
  };

  return (
    <div>
      <ContextBar>
        <Chip
          selected={selectedSport === 'ALL'}
          onClick={() => setSelectedSport('ALL')}
        >
          Tất cả
        </Chip>
        <Chip
          selected={selectedSport === 'BADMINTON'}
          onClick={() => setSelectedSport('BADMINTON')}
          icon={<IconBadminton style={{ width: '16px', height: '16px' }} />}
        >
          Cầu lông
        </Chip>
        <Chip
          selected={selectedSport === 'FOOTBALL'}
          onClick={() => setSelectedSport('FOOTBALL')}
          icon={<IconFootball style={{ width: '16px', height: '16px' }} />}
        >
          Bóng đá
        </Chip>
        <Chip
          selected={Boolean(selectedDate)}
          icon={<Calendar size={14} aria-hidden="true" />}
          onClick={() => {
            const pick = prompt('Nhập ngày lọc (YYYY-MM-DD) hoặc để trống để bỏ lọc:', selectedDate);
            if (pick !== null) setSelectedDate(pick.trim());
          }}
        >
          {selectedDate ? formatDay(`${selectedDate}T12:00:00`) : 'Chọn ngày'}
        </Chip>
      </ContextBar>

      <div style={{ paddingTop: '52px', paddingBottom: '24px' }}>
        {actionError && (
          <div
            role="alert"
            style={{
              padding: 'var(--space-sm) var(--space-base)',
              backgroundColor: 'var(--color-status-no-bg)',
              color: 'var(--color-status-no)',
              font: 'var(--font-meta)',
            }}
          >
            {actionError}
          </div>
        )}

        {matches === null ? null : matches.length === 0 ? (
          <EmptyState
            message={error || 'Hiện chưa có trận mở nào.'}
            actionLabel="Mở trận"
            onAction={() => navigate('/lich-cua-toi')}
          />
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)', padding: 'var(--space-sm) 0' }}>
            {matches.map((m) => {
              const isFull = m.joinedCount >= m.capacity;
              const emptySeatsCount = Math.max(0, m.capacity - m.joinedCount);

              return (
                <article
                  key={m.id}
                  style={{
                    backgroundColor: 'var(--color-surface)',
                    display: 'flex',
                    flexDirection: 'column',
                  }}
                >
                  {/* Post head: host avatar, name, court and time, status badge */}
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: 'var(--space-sm)',
                      padding: '12px var(--space-base) 6px',
                    }}
                  >
                    <span
                      style={{
                        width: '40px',
                        height: '40px',
                        borderRadius: 'var(--radius-full)',
                        backgroundColor: 'var(--color-status-ok-bg)',
                        color: 'var(--color-primary)',
                        display: 'grid',
                        placeItems: 'center',
                        font: 'var(--font-body-strong)',
                        flex: 'none',
                      }}
                    >
                      {m.hostName.charAt(0).toUpperCase()}
                    </span>
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <b style={{ font: 'var(--font-body-strong)', display: 'block', color: 'var(--color-ink)' }}>
                        {m.hostName}
                      </b>
                      <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                        {m.venueName} · {m.courtName}
                      </span>
                    </div>
                    <StatusBadge status={m.status} />
                  </div>

                  {/* Post body: sport, time, price, seats */}
                  <div style={{ padding: '4px var(--space-base) 12px' }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)', font: 'var(--font-body)', margin: 'var(--space-xs) 0' }}>
                      <SportIcon sport={m.sport} style={{ width: '18px', height: '18px', color: 'var(--color-primary)' }} />
                      <span>{formatDay(m.startAt)} · {formatTime(m.startAt)}–{formatTime(m.endAt)}</span>
                    </div>

                    <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)', marginTop: 'var(--space-sm)' }}>
                      {/* Seat avatars */}
                      <div style={{ display: 'flex', alignItems: 'center' }}>
                        {Array.from({ length: m.joinedCount }).map((_, i) => (
                          <span
                            key={`joined-${i}`}
                            style={{
                              width: '26px',
                              height: '26px',
                              borderRadius: 'var(--radius-full)',
                              backgroundColor: 'var(--color-status-ok-bg)',
                              color: 'var(--color-primary)',
                              border: '2px solid var(--color-surface)',
                              marginLeft: i > 0 ? '-6px' : 0,
                              display: 'grid',
                              placeItems: 'center',
                              fontSize: '11px',
                              fontWeight: 700,
                            }}
                          >
                            ✓
                          </span>
                        ))}
                        {Array.from({ length: emptySeatsCount }).map((_, i) => (
                          <span
                            key={`empty-${i}`}
                            style={{
                              width: '26px',
                              height: '26px',
                              borderRadius: 'var(--radius-full)',
                              backgroundColor: 'var(--color-surface)',
                              border: '1.5px dashed var(--color-line)',
                              marginLeft: m.joinedCount > 0 || i > 0 ? '-6px' : 0,
                              display: 'inline-block',
                            }}
                          />
                        ))}
                      </div>

                      <span style={{ font: 'var(--font-numeric)', color: 'var(--color-ink-muted)', fontSize: '13px' }}>
                        {m.joinedCount}/{m.capacity} · {formatVnd(m.pricePerSlot)}/suất
                      </span>
                    </div>
                  </div>

                  {/* Post actions: Chi tiết & Vào trận */}
                  <div
                    style={{
                      display: 'flex',
                      borderTop: '1px solid var(--color-line)',
                    }}
                  >
                    <button
                      type="button"
                      onClick={() => navigate(`/phong-cho/${m.id}`)}
                      style={{
                        flex: 1,
                        height: '44px',
                        border: 'none',
                        background: 'none',
                        font: 'var(--font-body-strong)',
                        color: 'var(--color-ink-muted)',
                        cursor: 'pointer',
                      }}
                    >
                      Chi tiết
                    </button>
                    {isFull ? (
                      <span
                        style={{
                          flex: 1,
                          height: '44px',
                          display: 'grid',
                          placeItems: 'center',
                          font: 'var(--font-body-strong)',
                          color: 'var(--color-ink-muted)',
                        }}
                      >
                        Trận đã đủ người
                      </span>
                    ) : (
                      <button
                        type="button"
                        disabled={joiningId === m.id}
                        onClick={() => handleJoin(m)}
                        style={{
                          flex: 1,
                          height: '44px',
                          border: 'none',
                          background: 'none',
                          font: 'var(--font-body-strong)',
                          color: 'var(--color-primary)',
                          cursor: 'pointer',
                          display: 'inline-flex',
                          alignItems: 'center',
                          justifyContent: 'center',
                          gap: 'var(--space-xs)',
                        }}
                      >
                        <Users size={16} aria-hidden="true" />
                        <span>{joiningId === m.id ? 'Đang vào...' : 'Vào trận'}</span>
                      </button>
                    )}
                  </div>
                </article>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
