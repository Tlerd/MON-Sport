import type { MatchDetailView } from '@monsport/shared';
import { useEffect, useState } from 'react';
import { useNavigate, useOutletContext, useParams } from 'react-router';
import { EmptyState } from '../../components/EmptyState.tsx';
import { StatusBadge } from '../../components/StatusBadge.tsx';
import { SportIcon } from '../../components/icons.tsx';
import { api, ApiError } from '../../lib/api.ts';
import { formatDay, formatTime, formatVnd } from '../../lib/format.ts';
import { useSession } from '../../lib/session.tsx';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function MatchDetailScreen() {
  const { matchId } = useParams<{ matchId: string }>();
  const navigate = useNavigate();
  const { user } = useSession();
  const { setTitle, setOnBack } = useOutletContext<ShellContextType>();

  const [match, setMatch] = useState<MatchDetailView | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [actionBusy, setActionBusy] = useState(false);

  useEffect(() => {
    setTitle('Chi tiết trận');
    setOnBack(() => () => navigate('/phong-cho'));
    return () => {
      setTitle(undefined);
      setOnBack(undefined);
    };
  }, [navigate, setTitle, setOnBack]);

  const loadMatch = async () => {
    if (!matchId) return;
    try {
      const data = await api<MatchDetailView>(`/api/matches/${matchId}`);
      setMatch(data);
      setLoading(false);
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'Không tải được chi tiết trận');
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadMatch();
  }, [matchId]);

  if (loading) return null;
  if (!match) return <EmptyState message={error || 'Không tìm thấy trận này.'} actionLabel="Quay lại phòng chờ" onAction={() => navigate('/phong-cho')} />;

  const isHost = user?.id === match.hostId;
  const isJoined = Boolean(user && match.players.some((p) => p.userId === user.id));
  const isFull = match.joinedCount >= match.capacity;

  const handleJoin = async () => {
    if (!user) {
      navigate('/dang-nhap', { state: { from: `/phong-cho/${matchId}` } });
      return;
    }
    setActionBusy(true);
    setError('');
    try {
      await api(`/api/matches/${match.id}/join`, { method: 'POST' });
      await loadMatch();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'Không vào trận được');
    } finally {
      setActionBusy(false);
    }
  };

  const handleLeave = async () => {
    if (!confirm('Bạn có chắc muốn rời trận này?')) return;
    setActionBusy(true);
    setError('');
    try {
      await api(`/api/matches/${match.id}/leave`, { method: 'POST' });
      await loadMatch();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'Không rời trận được');
    } finally {
      setActionBusy(false);
    }
  };

  const handleCancelMatch = async () => {
    if (!confirm('Bạn có chắc muốn hủy trận này không?')) return;
    setActionBusy(true);
    setError('');
    try {
      await api(`/api/matches/${match.id}/cancel`, { method: 'POST' });
      navigate('/phong-cho');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'Không hủy trận được');
      setActionBusy(false);
    }
  };

  return (
    <div style={{ padding: 'var(--space-base)', display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
      {error && (
        <div
          role="alert"
          style={{
            padding: 'var(--space-sm) var(--space-base)',
            backgroundColor: 'var(--color-status-no-bg)',
            color: 'var(--color-status-no)',
            font: 'var(--font-meta)',
            borderRadius: 'var(--radius-sm)',
          }}
        >
          {error}
        </div>
      )}

      {/* Match card summary */}
      <div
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
          <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)' }}>
            <span
              style={{
                width: '36px',
                height: '36px',
                borderRadius: 'var(--radius-sm)',
                backgroundColor: 'var(--color-status-ok-bg)',
                color: 'var(--color-primary)',
                display: 'grid',
                placeItems: 'center',
              }}
            >
              <SportIcon sport={match.sport} style={{ width: '22px', height: '22px' }} />
            </span>
            <div>
              <h2 style={{ margin: 0, font: 'var(--font-headline-mobile)', color: 'var(--color-ink)' }}>
                {match.venueName} · {match.courtName}
              </h2>
              <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)' }}>
                {formatDay(match.startAt)} · {formatTime(match.startAt)}–{formatTime(match.endAt)}
              </span>
            </div>
          </div>
          <StatusBadge status={match.status} />
        </div>

        <div
          style={{
            display: 'grid',
            gridTemplateColumns: '1fr 1fr',
            gap: 'var(--space-sm)',
            marginTop: 'var(--space-xs)',
            paddingTop: 'var(--space-sm)',
            borderTop: '1px solid var(--color-line)',
            font: 'var(--font-body)',
          }}
        >
          <div>
            <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)', display: 'block' }}>
              Giá mỗi suất:
            </span>
            <b style={{ font: 'var(--font-numeric)', color: 'var(--color-primary)' }}>
              {formatVnd(match.pricePerSlot)}
            </b>
          </div>
          <div>
            <span style={{ font: 'var(--font-meta)', color: 'var(--color-ink-muted)', display: 'block' }}>
              Số lượng:
            </span>
            <b style={{ font: 'var(--font-numeric)' }}>
              {match.joinedCount} / {match.capacity} người
            </b>
          </div>
        </div>
      </div>

      {/* Players List */}
      <div
        style={{
          backgroundColor: 'var(--color-surface)',
          padding: 'var(--space-base)',
          borderRadius: 'var(--radius-md)',
        }}
      >
        <h3 style={{ margin: '0 0 var(--space-md)', font: 'var(--font-headline-mobile)' }}>
          Danh sách người tham gia ({match.joinedCount}/{match.capacity})
        </h3>
        <ul style={{ listStyle: 'none', margin: 0, padding: 0, display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)' }}>
          {match.players.map((player) => {
            const playerIsHost = player.userId === match.hostId;
            return (
              <li
                key={player.userId}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 'var(--space-sm)',
                  padding: 'var(--space-xs) 0',
                }}
              >
                <span
                  style={{
                    width: '32px',
                    height: '32px',
                    borderRadius: 'var(--radius-full)',
                    backgroundColor: playerIsHost ? 'var(--color-status-wait-bg)' : 'var(--color-status-ok-bg)',
                    color: playerIsHost ? 'var(--color-status-wait)' : 'var(--color-primary)',
                    display: 'grid',
                    placeItems: 'center',
                    font: 'var(--font-label)',
                  }}
                >
                  {player.name.charAt(0).toUpperCase()}
                </span>
                <span style={{ font: 'var(--font-body)', flex: 1, color: 'var(--color-ink)' }}>
                  {player.name}
                </span>
                {playerIsHost && (
                  <span
                    style={{
                      font: 'var(--font-label)',
                      fontSize: '11px',
                      padding: '2px 8px',
                      borderRadius: 'var(--radius-full)',
                      backgroundColor: 'var(--color-status-wait-bg)',
                      color: 'var(--color-status-wait)',
                    }}
                  >
                    Chủ trận
                  </span>
                )}
              </li>
            );
          })}
        </ul>
      </div>

      {/* Actions */}
      <div style={{ marginTop: 'var(--space-md)', display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)' }}>
        {isHost ? (
          <button
            type="button"
            disabled={actionBusy || match.status === 'CANCELLED'}
            onClick={handleCancelMatch}
            style={{
              width: '100%',
              height: '44px',
              backgroundColor: 'var(--color-status-no-bg)',
              color: 'var(--color-status-no)',
              font: 'var(--font-body-strong)',
              borderRadius: 'var(--radius-sm)',
              border: 'none',
              cursor: 'pointer',
            }}
          >
            Hủy trận
          </button>
        ) : isJoined ? (
          <button
            type="button"
            disabled={actionBusy}
            onClick={handleLeave}
            style={{
              width: '100%',
              height: '44px',
              backgroundColor: 'var(--color-canvas)',
              color: 'var(--color-status-no)',
              font: 'var(--font-body-strong)',
              borderRadius: 'var(--radius-sm)',
              border: 'none',
              cursor: 'pointer',
            }}
          >
            Rời trận
          </button>
        ) : match.status === 'OPEN' && !isFull ? (
          <button
            type="button"
            disabled={actionBusy}
            onClick={handleJoin}
            style={{
              width: '100%',
              height: '44px',
              backgroundColor: 'var(--color-primary)',
              color: 'var(--color-on-primary)',
              font: 'var(--font-body-strong)',
              borderRadius: 'var(--radius-sm)',
              border: 'none',
              cursor: 'pointer',
            }}
          >
            {actionBusy ? 'Đang xử lý...' : 'Vào trận'}
          </button>
        ) : null}
      </div>
    </div>
  );
}
