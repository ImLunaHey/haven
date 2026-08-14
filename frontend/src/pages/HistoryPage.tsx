import { useEffect, useMemo, useState, useTransition } from "react";
import { formatCapabilityValue } from "../capabilityValueFormat";
import type { Capability, Home } from "../types";
import HistoryQueryBoundary from "../components/HistoryQueryBoundary";
import HistoryRangeContent from "../components/HistoryRangeContent";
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

export default function HistoryPage({ home }: { home: Home }) {
  const sources = useMemo(() => historySources(home), [home]);
  const [selectedId, setSelectedId] = useState(() => initialSourceId(sources));
  const [range, setRange] = useState<HistoryRange>("24h");
  const [isUpdatePending, startUpdateTransition] = useTransition();
  const source = sources.find(({ capability }) => capability.id === selectedId);

  useEffect(() => {
    if (!source) setSelectedId(initialSourceId(sources));
  }, [source, sources]);

  return (
    <Page title="History" sub="Explore recorded readings from around your home">
      {source ? (
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] history-panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [padding:16px_18px] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [color:var(--text)] [background:var(--surface)] [box-shadow:var(--panel-shadow)] max-[720px]:[padding:13px]">
          <div className="history-source-bar max-[760px]:[align-items:stretch] max-[760px]:[flex-direction:column] max-[760px]:[&_label]:[min-width:0] [display:flex] [align-items:end] [justify-content:space-between] [gap:16px] [margin-bottom:24px] [padding-bottom:18px] [border-bottom:1px_solid_var(--separator)] [&_label]:[display:grid] [&_label]:[min-width:min(440px,100%)] [&_label]:[gap:6px] [&_label]:[color:var(--text-muted)] [&_label]:[font-size:10px] [&_select]:[width:100%] [&_select]:[border:1px_solid_var(--separator)] [&_select]:[border-radius:var(--control-radius)] [&_select]:[background:var(--surface-muted)] [&_select]:[color:var(--text)] [&_select]:[padding:10px_12px]">
            <label>
              Reading
              <select
                aria-label="History reading"
                value={source.capability.id}
                onChange={(event) => {
                  startUpdateTransition(() => setSelectedId(event.target.value));
                }}
              >
                {sources.map(({ capability, deviceName, roomName }) => (
                  <option key={capability.id} value={capability.id}>
                    {roomName} · {deviceName} · {capability.name}
                  </option>
                ))}
              </select>
            </label>
            <div aria-busy={isUpdatePending} className={`ranges [[data-theme=dark]_&]:[background:var(--surface-muted)] [[data-theme=dark]_&_button]:[color:var(--text-muted)] [[data-theme=dark]_&_button.active]:[color:var(--text)] [[data-theme=dark]_&_button.active]:[background:#3a3b40] [[data-theme=dark]_&_button.active]:[box-shadow:none] [display:grid] [grid-template-columns:repeat(5,minmax(42px,1fr))] [background:var(--surface-muted)] [border-radius:var(--control-radius)] [padding:3px] [height:min-content] [&_button]:[border:0] [&_button]:[background:none] [&_button]:[min-width:0] [&_button]:[padding:7px_10px] [&_button]:[font-size:11px] [&_button]:[color:#617087] [&_button]:[border-radius:8px] [&_button.active]:[background:white] [&_button.active]:[color:#3478f6] [&_button.active]:[box-shadow:0_2px_7px_#0000000c] max-[720px]:[display:grid] max-[720px]:[grid-template-columns:repeat(5,minmax(0,1fr))] max-[720px]:[width:100%] max-[720px]:[&_button]:[padding-inline:8px] ${isUpdatePending ? "opacity-70" : ""}`}>
              {HISTORY_RANGES.map(({ value, shortLabel, label }) => (
                <button
                  aria-label={label}
                  aria-pressed={range === value}
                  key={value}
                  className={range === value ? "active [[data-theme=dark]_nav_a&]:[color:#f0f3f8] [[data-theme=dark]_nav_a&]:[background:#2b2d32] [nav_a&]:[color:#1760d8] [nav_a&]:[background:#e8efff]" : ""}
                  onClick={() => {
                    startUpdateTransition(() => setRange(value));
                  }}
                  title={label}
                  type="button"
                >
                  {shortLabel}
                </button>
              ))}
              <span className="sr-only" role="status">{isUpdatePending ? "Updating history…" : ""}</span>
            </div>
          </div>
          <div className="history-head [display:flex] [justify-content:space-between] [&_small]:[color:#7f8a9a] [&_h2]:[font-size:35px] [&_h2]:[margin:7px_0_0] [&_p]:[font-size:12px] [&_p]:[color:#4cad81] max-[720px]:[gap:20px] max-[720px]:[flex-direction:column]">
            <div>
              <small>{source.roomName.toUpperCase()} · {source.deviceName.toUpperCase()}</small>
              <h2>{formatCapabilityValue(source.capability)}</h2>
              <p>{source.capability.name} · current reading</p>
            </div>
          </div>
          <HistoryQueryBoundary capabilityId={source.capability.id} loadingMessage="Loading history…" range={range}>
            <HistoryRangeContent capability={source.capability} range={range} />
          </HistoryQueryBoundary>
        </section>
      ) : (
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] history-empty [padding:28px] [&_h2]:[margin:0_0_6px] [&_h2]:[font-size:16px] [&_p]:[margin:0] [&_p]:[color:var(--text-muted)] [&_p]:[font-size:12px]">
          <h2>No numeric readings yet</h2>
          <p>Temperature, humidity, power and other measured values will appear here once a device reports them.</p>
        </section>
      )}
    </Page>
  );
}
