import type { Sport, VenueView } from '@monsport/shared';
import { Search } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useNavigate, useOutletContext } from 'react-router';
import { Chip } from '../../components/Chip.tsx';
import { ContextBar } from '../../components/ContextBar.tsx';
import { EmptyState } from '../../components/EmptyState.tsx';
import { IconBadminton, IconFootball, SportIcon } from '../../components/icons.tsx';
import { api } from '../../lib/api.ts';
import { hhmm } from '../../lib/format.ts';
import type { ShellContextType } from '../../lib/shell-context.ts';

export function VenueListScreen() {
  const navigate = useNavigate();
  const { setTitle, setOnBack, setTopBarActions } = useOutletContext<ShellContextType>();

  const [venues, setVenues] = useState<VenueView[]>([]);
  const [selectedSport, setSelectedSport] = useState<string>('ALL');
  const [searchOpen, setSearchOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setTitle(undefined); // Logo monsport
    setOnBack(undefined);
  }, [setTitle, setOnBack]);

  useEffect(() => {
    setTopBarActions(
      <button
        type="button"
        onClick={() => setSearchOpen((prev) => !prev)}
        aria-label="Tìm kiếm"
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
        <Search size={20} aria-hidden="true" />
      </button>,
    );
    return () => setTopBarActions(undefined);
  }, [setTopBarActions]);

  useEffect(() => {
    api<VenueView[]>('/api/venues')
      .then((data) => {
        setVenues(data);
        setLoading(false);
      })
      .catch(() => {
        setVenues([]);
        setLoading(false);
      });
  }, []);

  const filtered = venues.filter((venue) => {
    const matchesSport =
      selectedSport === 'ALL' ||
      venue.courts.some((c) => c.sport === selectedSport);
    const matchesQuery =
      !query ||
      venue.name.toLowerCase().includes(query.toLowerCase()) ||
      venue.address.toLowerCase().includes(query.toLowerCase());
    return matchesSport && matchesQuery;
  });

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
      </ContextBar>

      <div style={{ paddingTop: '52px' }}>
        {searchOpen && (
          <div
            style={{
              padding: 'var(--space-sm) var(--space-base)',
              backgroundColor: 'var(--color-surface)',
              borderBottom: '1px solid var(--color-line)',
            }}
          >
            <input
              type="search"
              placeholder="Tìm theo tên đơn vị hoặc địa chỉ..."
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              autoFocus
              style={{
                width: '100%',
                height: '44px',
                borderRadius: 'var(--radius-sm)',
                border: '1px solid var(--color-line)',
                padding: '0 var(--space-md)',
                font: 'var(--font-body)',
                backgroundColor: 'var(--color-surface)',
                color: 'var(--color-ink)',
              }}
            />
          </div>
        )}

        {!loading && filtered.length === 0 ? (
          <EmptyState message="Không tìm thấy đơn vị nào phù hợp." />
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-sm)', padding: 'var(--space-sm) 0' }}>
            {filtered.map((venue) => {
              const primarySport: Sport = venue.courts[0]?.sport ?? 'BADMINTON';
              const minPrice = Math.min(...venue.courts.map((c) => c.priceNormal));
              const maxPrice = Math.max(...venue.courts.map((c) => c.pricePeak));
              const priceText =
                minPrice === maxPrice
                  ? `${Math.round(minPrice / 1000)}k`
                  : `${Math.round(minPrice / 1000)}k–${Math.round(maxPrice / 1000)}k`;

              return (
                <div
                  key={venue.id}
                  onClick={() => navigate(`/san/${venue.id}`)}
                  role="button"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') navigate(`/san/${venue.id}`);
                  }}
                  style={{
                    backgroundColor: 'var(--color-surface)',
                    padding: '14px var(--space-base)',
                    cursor: 'pointer',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 'var(--space-xs)',
                  }}
                >
                  {/* Line 1: icon and name */}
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
                      <SportIcon sport={primarySport} style={{ width: '20px', height: '20px' }} />
                    </span>
                    <h2
                      style={{
                        margin: 0,
                        font: 'var(--font-headline-mobile)',
                        color: 'var(--color-ink)',
                        flex: 1,
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                        whiteSpace: 'nowrap',
                      }}
                    >
                      {venue.name}
                    </h2>
                  </div>

                  {/* Line 2: number of courts and address */}
                  <div
                    style={{
                      font: 'var(--font-meta)',
                      color: 'var(--color-ink-muted)',
                      overflow: 'hidden',
                      textOverflow: 'ellipsis',
                      whiteSpace: 'nowrap',
                    }}
                  >
                    {venue.courts.length} sân · {venue.address}
                  </div>

                  {/* Line 3: price range and opening hours */}
                  <div
                    style={{
                      font: 'var(--font-meta)',
                      color: 'var(--color-ink-muted)',
                      display: 'flex',
                      alignItems: 'center',
                      gap: 'var(--space-md)',
                    }}
                  >
                    <span style={{ font: 'var(--font-numeric)', color: 'var(--color-primary)' }}>
                      {priceText}/giờ
                    </span>
                    <span>
                      {hhmm(venue.opensAt)}–{hhmm(venue.closesAt)}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
