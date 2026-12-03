import { api, errorMessage } from '@monsport/client';
import type { PlayerRatingView } from '@monsport/shared';
import { Star } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Sheet } from '../../components/Sheet.tsx';
import { useAction } from '../../hooks/useAction.ts';

const STAR_VALUES = [1, 2, 3, 4, 5] as const;

function RatingRow({ matchId, player }: { matchId: string; player: PlayerRatingView }) {
  const [stars, setStars] = useState<number | null>(player.stars);
  const [noShow, setNoShow] = useState<boolean>(player.noShow ?? false);
  const { run, busy: saving, error, setError } = useAction();
  const [saved, setSaved] = useState(false);

  const canSave = !saving && (stars !== null || noShow);

  async function handleSave() {
    if (!canSave) return;
    setSaved(false);
    await run(async () => {
      await api<PlayerRatingView>(`/api/matches/${matchId}/ratings/${player.userId}`, {
        method: 'PUT',
        json: {
          stars: noShow ? null : stars,
          noShow,
        },
      });
      setSaved(true);
    }, 'Không lưu được điểm');
  }

  return (
    <li
      style={{
        display: 'flex',
        flexDirection: 'column',
        gap: 'var(--space-xs)',
        padding: 'var(--space-sm) 0',
        borderTop: '1px solid var(--color-line)',
        minWidth: 0,
      }}
    >
      <span style={{ font: 'var(--font-body-strong)', color: 'var(--color-ink)', overflowWrap: 'anywhere' }}>
        {player.name}
      </span>

      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 'var(--space-xs)', minWidth: 0 }}>
        {STAR_VALUES.map((n) => {
          const filled = !noShow && stars !== null && n <= stars;
          return (
            <button
              key={n}
              type="button"
              aria-label={`${player.name} ${n} sao`}
              aria-pressed={stars === n}
              disabled={noShow || saving}
              onClick={() => {
                setStars(n);
                setSaved(false);
                setError(null);
              }}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                justifyContent: 'center',
                minHeight: '44px',
                minWidth: '44px',
                padding: 0,
                borderRadius: 'var(--radius-sm)',
                border: `1px solid ${filled ? 'var(--color-primary)' : 'var(--color-line)'}`,
                backgroundColor: filled ? 'var(--color-status-ok-bg)' : 'var(--color-surface)',
                color: filled ? 'var(--color-primary)' : 'var(--color-ink-muted)',
                cursor: noShow || saving ? 'not-allowed' : 'pointer',
                opacity: noShow || saving ? 0.6 : 1,
              }}
            >
              <Star size={18} strokeWidth={1.75} aria-hidden="true" fill={filled ? 'currentColor' : 'none'} />
            </button>
          );
        })}
      </div>

      <div
        style={{
          display: 'flex',
          flexWrap: 'wrap',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: 'var(--space-sm)',
          minWidth: 0,
        }}
      >
        <label
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: 'var(--space-xs)',
            minHeight: '44px',
            font: 'var(--font-body)',
            color: 'var(--color-ink)',
            cursor: saving ? 'not-allowed' : 'pointer',
          }}
        >
          <input
            type="checkbox"
            checked={noShow}
            disabled={saving}
            onChange={(e) => {
              const checked = e.target.checked;
              setNoShow(checked);
              if (checked) {
                setStars(null);
              }
              setSaved(false);
              setError(null);
            }}
          />
          <span>Vắng mặt</span>
        </label>

        <button
          type="button"
          disabled={!canSave}
          onClick={() => void handleSave()}
          style={{
            minHeight: '44px',
            minWidth: '44px',
            padding: '0 var(--space-base)',
            border: 'none',
            borderRadius: 'var(--radius-sm)',
            backgroundColor: 'var(--color-primary)',
            color: 'var(--color-on-primary)',
            font: 'var(--font-body-strong)',
            cursor: canSave ? 'pointer' : 'not-allowed',
            opacity: canSave ? 1 : 0.6,
          }}
        >
          Lưu
        </button>
      </div>

      {saved && (
        <span role="status" style={{ font: 'var(--font-meta)', color: 'var(--color-status-ok)' }}>
          Đã lưu
        </span>
      )}
      {error && (
        <span role="alert" style={{ font: 'var(--font-meta)', color: 'var(--color-status-no)' }}>
          {error}
        </span>
      )}
    </li>
  );
}

export function RatingSheet({ matchId, onClose }: { matchId: string | null; onClose: () => void }) {
  const [players, setPlayers] = useState<PlayerRatingView[]>([]);
  const [loading, setLoading] = useState(false);
  const [fetchedMatchId, setFetchedMatchId] = useState<string | null>(null);
  const [error, setError] = useState('');

  useEffect(() => {
    if (!matchId) {
      setPlayers([]);
      setLoading(false);
      setFetchedMatchId(null);
      setError('');
      return;
    }
    let active = true;
    setLoading(true);
    setError('');
    api<PlayerRatingView[]>(`/api/matches/${matchId}/ratings`)
      .then((data) => {
        if (active) {
          setPlayers(data);
          setFetchedMatchId(matchId);
          setLoading(false);
        }
      })
      .catch((err) => {
        if (active) {
          setError(errorMessage(err, 'Không tải được danh sách người chơi'));
          setFetchedMatchId(matchId);
          setLoading(false);
        }
      });
    return () => {
      active = false;
    };
  }, [matchId]);

  const isLoading = matchId !== null && (loading || fetchedMatchId !== matchId);

  return (
    <Sheet open={matchId !== null} onClose={onClose} title="Chấm điểm người chơi">
      {isLoading && (
        <p style={{ margin: 0, font: 'var(--font-body)', color: 'var(--color-ink-muted)' }}>
          Đang tải
        </p>
      )}
      {!isLoading && error && (
        <p role="alert" style={{ margin: 0, font: 'var(--font-meta)', color: 'var(--color-status-no)' }}>
          {error}
        </p>
      )}
      {!isLoading && !error && players.length === 0 && (
        <p style={{ margin: 0, font: 'var(--font-body)', color: 'var(--color-ink-muted)' }}>
          Không có người chơi nào để chấm điểm
        </p>
      )}
      {matchId && !isLoading && !error && players.length > 0 && (
        <ul
          style={{
            listStyle: 'none',
            margin: 0,
            padding: 0,
            display: 'flex',
            flexDirection: 'column',
            gap: 'var(--space-xs)',
            minWidth: 0,
          }}
        >
          {players.map((p) => (
            <RatingRow key={`${matchId}-${p.userId}`} matchId={matchId} player={p} />
          ))}
        </ul>
      )}
    </Sheet>
  );
}
