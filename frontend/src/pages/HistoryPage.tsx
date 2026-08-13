import { useCallback, useEffect, useMemo, useState } from "react";
import { displayValue } from "../domain";
import type { Capability, HistoryPoint, Home } from "../types";
import MiniChart from "../components/MiniChart";
import Page from "../components/Page";
import { HISTORY_RANGES, type HistoryRange } from "../historyRanges";

type HistorySource = {
  capability: Capability;
  deviceName: string;
  roomName: string;
};

function historySources(home: Home): HistorySource[] {
  const roomSources = home.rooms.flatMap((room) =>
    room.devices.flatMap((device) =>
      device.capabilities
        .filter((capability) => typeof capability.value === "number")
        .map((capability) => ({
          capability,
          deviceName: device.name,
          roomName: room.name,
        })),
    ),
  );
  const serviceSources = home.services.flatMap((device) =>
    device.capabilities
      .filter((capability) => typeof capability.value === "number")
      .map((capability) => ({ capability, deviceName: device.name, roomName: "Services" })),
  );
  return [...roomSources, ...serviceSources];
}

function initialSourceId(sources: HistorySource[]) {
  return (
    sources.find(
      ({ capability, roomName }) =>
        roomName === "Lounge" && capability.kind === "temperature",
    )?.capability.id ?? sources[0]?.capability.id ?? ""
  );
}

function statistic(value: number | undefined, unit?: string | null) {
  return value == null ? "—" : `${value.toFixed(1)}${unit ?? ""}`;
}

export default function HistoryPage({ home }: { home: Home }) {
  const sources = useMemo(() => historySources(home), [home]);
  const [selectedId, setSelectedId] = useState(() => initialSourceId(sources));
  const [range, setRange] = useState<HistoryRange>("24h");
  const [points, setPoints] = useState<HistoryPoint[]>([]);
  const source = sources.find(({ capability }) => capability.id === selectedId);

  useEffect(() => {
    if (!source) setSelectedId(initialSourceId(sources));
  }, [source, sources]);

  const capture = useCallback((items: HistoryPoint[]) => setPoints(items), []);
  const recordedPoints = points.filter((point) => point.recording_state === "recorded" && point.value != null);
  const values = recordedPoints.map((point) => point.value as number);
  const min = values.length ? Math.min(...values) : undefined;
  const max = values.length ? Math.max(...values) : undefined;
  const avg = values.length
    ? values.reduce((total, value) => total + value, 0) / values.length
    : undefined;

  return (
    <Page title="History" sub="Explore recorded readings from around your home">
      {source ? (
        <section className="panel history-panel">
          <div className="history-source-bar">
            <label>
              Reading
              <select
                aria-label="History reading"
                value={source.capability.id}
                onChange={(event) => {
                  setPoints([]);
                  setSelectedId(event.target.value);
                }}
              >
                {sources.map(({ capability, deviceName, roomName }) => (
                  <option key={capability.id} value={capability.id}>
                    {roomName} · {deviceName} · {capability.name}
                  </option>
                ))}
              </select>
            </label>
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
          <div className="history-head">
            <div>
              <small>{source.roomName.toUpperCase()} · {source.deviceName.toUpperCase()}</small>
              <h2>{displayValue(source.capability)}</h2>
              <p>{source.capability.name} · current reading</p>
            </div>
          </div>
          <MiniChart capability={source.capability} range={range} onData={capture} />
          <div className="history-stats">
            <div>
              <b>{statistic(avg, source.capability.unit)}</b>
              <small>Recorded average</small>
            </div>
            <div>
              <b>{statistic(max, source.capability.unit)}</b>
              <small>Recorded maximum</small>
            </div>
            <div>
              <b>{statistic(min, source.capability.unit)}</b>
              <small>Recorded minimum</small>
            </div>
            <div>
              <b>{recordedPoints.length}</b>
              <small>Recorded readings</small>
            </div>
          </div>
        </section>
      ) : (
        <section className="panel history-empty">
          <h2>No numeric readings yet</h2>
          <p>Temperature, humidity, power and other measured values will appear here once a device reports them.</p>
        </section>
      )}
    </Page>
  );
}
