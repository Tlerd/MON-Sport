import {
  bookingPrice,
  minuteOfDayVN,
  vnDateString,
  type CourtView,
  type Sport,
} from '@monsport/shared';
import { DURATIONS, durationLabel, formatVnd, hhmm, slotAt } from '@monsport/client';
import { useState } from 'react';
import { Chip } from '../../../components/Chip.tsx';
import { SportIcon } from '../../../components/SportIcon.tsx';
import {
  firstWindow,
  isPeakMinute,
  windowsFor,
  type SlotCellInfo,
  type TimeWindow,
  type WindowId,
} from '../../../components/slotGridModel.ts';

export interface CourtPickerProps {
  courts: CourtView[];
  date: string;
  cells: Record<string, SlotCellInfo[]>;
  duration: number;
  opensAt: number;
  closesAt: number;
  selectedCourtId: string | null;
  selectedStart: number | null;
  onPick: (courtId: string, minute: number) => void;
  onDurationChange: (duration: number) => void;
  now?: Date;
}

const SPORT_LABEL: Record<Sport, string> = {
  FOOTBALL: 'Bóng đá',
  BADMINTON: 'Cầu lông',
};

function getCellStatus(courtCells: SlotCellInfo[] | undefined, minute: number): SlotCellInfo['status'] {
  if (!courtCells) return 'free';
  return courtCells.find((c) => c.startMinute === minute)?.status ?? 'free';
}

function fitsDuration(
  courtCells: SlotCellInfo[] | undefined,
  startMinute: number,
  duration: number,
  closesAt: number,
  pastBefore: number,
): boolean {
  if (startMinute + duration > closesAt) return false;
  for (let t = startMinute; t < startMinute + duration; t += 30) {
    if (t < pastBefore) return false;
    if (getCellStatus(courtCells, t) !== 'free') return false;
  }
  return true;
}

function countFreeStarts(
  courtCells: SlotCellInfo[] | undefined,
  window: TimeWindow,
  duration: number,
  closesAt: number,
  pastBefore: number,
): number {
  let count = 0;
  for (let m = window.from; m < window.to; m += 30) {
    if (fitsDuration(courtCells, m, duration, closesAt, pastBefore)) count++;
  }
  return count;
}

export function CourtPicker({
  courts,
  date,
  cells,
  duration,
  opensAt,
  closesAt,
  selectedCourtId,
  selectedStart,
  onPick,
  onDurationChange,
  now = new Date(),
}: CourtPickerProps) {
  const windows = windowsFor(opensAt, closesAt);
  const [chosen, setChosen] = useState<{ key: string; id: WindowId } | null>(null);
  const key = `${date}|${opensAt}|${closesAt}`;
  const activeWindowId =
    (chosen?.key === key ? chosen.id : firstWindow(windows, date, now)) ?? windows[0]?.id;
  const activeWindow = windows.find((w) => w.id === activeWindowId) ?? windows[0];
  const pastBefore = date === vnDateString(now) ? minuteOfDayVN(now) : -1;

  if (courts.length === 0) {
    return <p className="court-empty">Chưa có sân.</p>;
  }

  return (
    <div className="court-picker" role="region" aria-label={`Chọn sân ngày ${date}`}>
      <div className="court-tools">
        <div className="court-tool">
          <span className="court-tool-label">Chơi bao lâu?</span>
          <div className="court-windows" role="group" aria-label="Chơi bao lâu">
            {DURATIONS.map((d) => (
              <Chip key={d} selected={d === duration} onClick={() => onDurationChange(d)}>
                {durationLabel(d)}
              </Chip>
            ))}
          </div>
        </div>
        <div className="court-tool">
          <span className="court-tool-label">Buổi nào?</span>
          <div className="court-windows slot-windows" role="group" aria-label="Buổi">
            {windows.map((w) => {
              const count = courts.reduce(
                (sum, c) => sum + countFreeStarts(cells[c.id], w, duration, closesAt, pastBefore),
                0,
              );
              return (
                <Chip
                  key={w.id}
                  selected={w.id === activeWindow?.id}
                  onClick={() => setChosen({ key, id: w.id })}
                >
                  {count > 0 ? w.name : `${w.name} · hết giờ`}
                </Chip>
              );
            })}
          </div>
        </div>
      </div>
      {courts.map((court) => {
        const courtCells = cells[court.id];
        const freeCount = activeWindow
          ? countFreeStarts(courtCells, activeWindow, duration, closesAt, pastBefore)
          : 0;
        const minutes: number[] = [];
        if (activeWindow) {
          for (let m = activeWindow.from; m < activeWindow.to; m += 30) {
            minutes.push(m);
          }
        }

        return (
          <article key={court.id} className="court-card">
            <header className="court-card-head">
              <div className="court-card-title">
                <h3>{court.name}</h3>
                <span className="court-card-sport">
                  <SportIcon sport={court.sport} size={15} />
                  <span>{SPORT_LABEL[court.sport]}</span>
                </span>
              </div>
              <span className="court-card-price tnum">
                {`${formatVnd(court.priceNormal)}/giờ · cao điểm ${formatVnd(court.pricePeak)}/giờ`}
              </span>
            </header>

            {freeCount === 0 && <p className="court-empty">Hết giờ trống buổi này</p>}

            <div className="court-slots">
              {minutes.map((minute) => {
                const past = minute < pastBefore;
                const status = getCellStatus(courtCells, minute);
                const taken = status !== 'free';

                if (past || taken) {
                  return (
                    <button
                      key={minute}
                      type="button"
                      disabled
                      className={['slot-start slot-cell', past ? 'past' : 'taken'].join(' ')}
                      aria-label={`${court.name} ${hhmm(minute)} ${past ? 'đã qua' : 'đã có người'}`}
                    >
                      <span className="slot-start-time tnum">{hhmm(minute)}</span>
                      <span className="slot-start-sub">{past ? 'Đã qua' : 'Đã đặt'}</span>
                    </button>
                  );
                }

                if (!fitsDuration(courtCells, minute, duration, closesAt, pastBefore)) {
                  return null;
                }

                const price = bookingPrice(
                  new Date(slotAt(date, minute)),
                  new Date(slotAt(date, minute + duration)),
                  court.priceNormal,
                  court.pricePeak,
                );
                const peak = isPeakMinute(minute);
                const selected = selectedCourtId === court.id && selectedStart === minute;

                return (
                  <button
                    key={minute}
                    type="button"
                    data-court-id={court.id}
                    data-minute={minute}
                    className={['slot-start slot-cell', 'free', peak ? 'peak' : '', selected ? 'on' : '']
                      .filter(Boolean)
                      .join(' ')}
                    aria-pressed={selected}
                    aria-label={`${court.name} ${hhmm(minute)} trống`}
                    onClick={() => onPick(court.id, minute)}
                  >
                    <span className="slot-start-time tnum">{hhmm(minute)}</span>
                    <span className="slot-start-price tnum">{formatVnd(price)}</span>
                    {peak && <span className="slot-start-peak">Cao điểm</span>}
                  </button>
                );
              })}
            </div>
          </article>
        );
      })}
    </div>
  );
}
