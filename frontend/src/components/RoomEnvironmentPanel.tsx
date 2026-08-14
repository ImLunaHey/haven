import { Cloudy, Droplets, Gauge, Sun, Thermometer, Wind } from "lucide-react";
import { useState, useTransition } from "react";
import { useManager } from "@lucid-softworks/dialog-manager";
import { capability, displayValue, numericValue, roomCapability, roomCapabilityReading } from "../domain";
import { formatCapabilityValue } from "../devicePresentation";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Room } from "../types";
import { HISTORY_RANGES, type HistoryRange } from "../historyRanges";
import CapabilityHistoryChart from "./CapabilityHistoryChart";
import AirQualityDetailModal from "./AirQualityDetailModal";
import { airQualityLevel } from "./airQualityLevels";
import { openHavenDialog } from "../dialogs";

const metricKinds: Array<{ kind: Capability["kind"]; label: string; icon: typeof Thermometer }> = [
  { kind: "temperature", label: "Temperature", icon: Thermometer },
  { kind: "humidity", label: "Humidity", icon: Droplets },
  { kind: "carbon_dioxide", label: "CO₂", icon: Wind },
  { kind: "pm25", label: "PM2.5", icon: Cloudy },
  { kind: "illuminance", label: "Light", icon: Sun },
];

export default function RoomEnvironmentPanel({ room }: { room: Room }) {
  const dialogs = useManager();
  const command = useDeviceCommand();
  const availableMetrics = metricKinds
    .map((metric) => ({ ...metric, reading: roomCapabilityReading(room, metric.kind) }))
    .filter((metric): metric is typeof metric & { reading: NonNullable<typeof metric.reading> } => Boolean(metric.reading))
    .map((metric) => ({ ...metric, capability: metric.reading.capability }));
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [range, setRange] = useState<HistoryRange>("24h");
  const [isChartPending, startChartTransition] = useTransition();
  const selected = availableMetrics.find((metric) => metric.capability.id === selectedId)
    ?? availableMetrics[0];
  const quality = roomCapability(room, "air_quality") ?? roomCapability(room, "aqi");
  const qualityPresentation = quality ? airQualityLevel(formatCapabilityValue(quality)) : null;
  const thermostat = room.devices.find((device) => capability(device, "target_temperature"));
  const target = thermostat && capability(thermostat, "target_temperature");
  const adjustTarget = (delta: number) => {
    if (!thermostat || !target) return;
    command.mutate({
      deviceId: thermostat.id,
      capabilityId: target.id,
      value: Math.round((numericValue(target) + delta) * 2) / 2,
    });
  };
  const openAirQuality = () => {
    if (!quality) return;
    openHavenDialog(dialogs, {
      id: `air-quality-${room.id}`,
      ariaLabel: `${room.name} air quality details`,
      render: (close) => (
        <AirQualityDetailModal
          carbonDioxide={roomCapability(room, "carbon_dioxide")}
          onClose={close}
          pm25={roomCapability(room, "pm25")}
          quality={quality}
          roomName={room.name}
        />
      ),
    });
  };

  return (
    <section className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm">
      <div className="mb-4 flex min-w-0 items-start justify-between gap-4">
        <div>
          <h2 className="m-0 text-sm font-semibold">Environment</h2>
          <p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Local readings and recorded trends</p>
        </div>
        {quality && (
          <button aria-label={`Open air quality details: ${qualityPresentation?.label}`} className={`flex shrink-0 items-center gap-2 rounded-full border-0 px-3 py-1.5 text-[10px] font-semibold transition hover:brightness-110 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)] ${qualityPresentation?.tone}`} onClick={openAirQuality} type="button">
            <Gauge className="size-3.5" />
            {qualityPresentation?.label} air
          </button>
        )}
      </div>

      <div className="mb-4 grid grid-cols-2 gap-2 sm:grid-cols-5">
        {availableMetrics.map((metric) => {
          const Icon = metric.icon;
          const active = selected?.capability.id === metric.capability.id;
          return (
            <button
              aria-label={`${metric.label}: ${displayValue(metric.capability)}${metric.reading.device.available ? "" : ", last recorded"}`}
              aria-pressed={active}
              className={`min-w-0 rounded-md border p-3 text-left transition ${active ? "border-[var(--accent)] bg-[var(--accent-soft)]" : "border-[var(--separator)] bg-[var(--surface-muted)] hover:border-[var(--text-muted)]"}`}
              key={metric.capability.id}
              onClick={() => {
                startChartTransition(() => setSelectedId(metric.capability.id));
              }}
              type="button"
            >
              <span className="mb-2 flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Icon className="size-3.5" />{metric.label}</span>
              <strong className="block truncate text-lg">{displayValue(metric.capability)}</strong>
              {!metric.reading.device.available && <small className="mt-1 block text-[8px] font-medium text-amber-500">Last recorded</small>}
            </button>
          );
        })}
      </div>

      {target && (
        <div className="mb-4 flex items-center gap-2 rounded-md bg-[var(--surface-muted)] p-2">
          <div className="flex min-w-0 flex-1 flex-col">
            <small className="text-[9px] text-[var(--text-muted)]">Target temperature</small>
            <b className="text-sm">{displayValue(target)}</b>
          </div>
          <button aria-label="Lower target temperature" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface)]" disabled={command.isPending} onClick={() => adjustTarget(-0.5)}>−</button>
          <button aria-label="Raise target temperature" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface)]" disabled={command.isPending} onClick={() => adjustTarget(0.5)}>+</button>
        </div>
      )}

      {selected ? (
        <>
          <div className="mb-3 flex justify-end">
            <div aria-busy={isChartPending} className={`flex rounded-md bg-[var(--surface-muted)] p-0.5 ${isChartPending ? "opacity-70" : ""}`} aria-label="History range">
              {HISTORY_RANGES.map(({ value, shortLabel, label }) => (
                <button
                  aria-label={label}
                  aria-pressed={range === value}
                  className={`rounded px-2.5 py-1.5 text-[9px] font-semibold ${range === value ? "bg-[var(--surface)] text-[var(--accent)] shadow-sm" : "text-[var(--text-muted)]"}`}
                  key={value}
                  onClick={() => {
                    startChartTransition(() => setRange(value));
                  }}
                  title={label}
                  type="button"
                >
                  {shortLabel}
                </button>
              ))}
              <span className="sr-only" role="status">{isChartPending ? "Updating history…" : ""}</span>
            </div>
          </div>
          <CapabilityHistoryChart capability={selected.capability} range={range} />
        </>
      ) : (
        <p className="m-0 rounded-md bg-[var(--surface-muted)] p-4 text-xs text-[var(--text-muted)]">Waiting for the first environmental reading.</p>
      )}
    </section>
  );
}
