import { useCallback, useState } from "react";
import { comfortLabel, displayValue, numericValue, roomCapability } from "../domain";
import type { HistoryPoint, Room } from "../types";
import MiniChart from "../components/MiniChart";
import Page from "../components/Page";
import { HISTORY_RANGES, type HistoryRange } from "../historyRanges";
export default function HistoryPage({ rooms }: { rooms: Room[] }) {
  const lounge = rooms.find((r) => r.name === "Lounge")!;
  const t = roomCapability(lounge, "temperature");
  const [range, setRange] = useState<HistoryRange>("24h");
  const [points, setPoints] = useState<HistoryPoint[]>([]);
  const capture = useCallback((items: HistoryPoint[]) => setPoints(items), []);
  const values = points.map((p) => p.value);
  const min = values.length ? Math.min(...values) : numericValue(t);
  const max = values.length ? Math.max(...values) : numericValue(t);
  const avg = values.length
    ? values.reduce((a, b) => a + b, 0) / values.length
    : numericValue(t);
  return (
    <Page title="History" sub="A calm view of how your home changes">
      <section className="panel history-panel">
        <div className="history-head">
          <div>
            <small>LOUNGE TEMPERATURE</small>
            <h2>{displayValue(t)}</h2>
            <p>Now · {comfortLabel(t)}</p>
          </div>
          <div className="ranges">
            {HISTORY_RANGES.map(({ value, shortLabel, label }) => (
              <button
                aria-label={label}
                aria-pressed={range === value}
                key={value}
                className={range === value ? "active" : ""}
                onClick={() => setRange(value)}
                title={label}
                type="button"
              >
                {shortLabel}
              </button>
            ))}
          </div>
        </div>
        <MiniChart capability={t} range={range} onData={capture} />
        <div className="history-stats">
          <div>
            <b>{avg.toFixed(1)}°</b>
            <small>Average</small>
          </div>
          <div>
            <b>{max.toFixed(1)}°</b>
            <small>Maximum</small>
          </div>
          <div>
            <b>{min.toFixed(1)}°</b>
            <small>Minimum</small>
          </div>
          <div>
            <b>{points.length}</b>
            <small>Readings</small>
          </div>
        </div>
      </section>
    </Page>
  );
}
