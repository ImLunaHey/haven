import { useMemo, useState } from "react";
import { Area, AreaChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { BrainCircuit, CalendarDays, PoundSterling, Sparkles, Zap } from "lucide-react";
import type { EnergyForecast, EnergyProjection, EnergyTariff } from "../types";
import { cumulativeEnergyCostPoints, formatEnergy, formatEnergyCost, formatMajorCurrency, formatPower } from "../energy";
import { recordingReasonLabels } from "./historyChartData";
import ChartTooltip from "./ChartTooltip";

type ForecastView = "power" | "cost";
type ForecastRange = "24h" | "7d" | "30d";

const rangeLabels: Record<ForecastRange, string> = {
  "24h": "24 hours",
  "7d": "7 days",
  "30d": "30 days",
};

function forecastTick(timestamp: string, range: ForecastRange) {
  const date = new Date(timestamp);
  if (range === "24h") return date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  if (range === "7d") return date.toLocaleDateString([], { weekday: "short", hour: "2-digit" });
  return date.toLocaleDateString([], { day: "numeric", month: "short" });
}

function confidenceLabel(projection: EnergyProjection) {
  if (projection.confidence === "high") return "High confidence";
  if (projection.confidence === "medium") return "Building confidence";
  return "Early estimate";
}

function forecastPoints(projection: EnergyProjection, range: ForecastRange) {
  if (range === "7d") return projection.points_7d;
  if (range === "30d") return projection.points_30d;
  return projection.points;
}

function partialCoverageFooter(payload: unknown) {
  if (!Array.isArray(payload)) return undefined;
  const chartPoint = payload.find((entry) => (
    typeof entry === "object" && entry != null && "payload" in entry
  ))?.payload;
  if (typeof chartPoint !== "object" || chartPoint == null) return undefined;
  if (!("known_power_w" in chartPoint) || !("recorded_coverage_percent" in chartPoint)) return undefined;
  if (typeof chartPoint.known_power_w !== "number" || typeof chartPoint.recorded_coverage_percent !== "number") return undefined;
  return `${chartPoint.recorded_coverage_percent.toFixed(0)}% meter coverage · unavailable devices excluded`;
}

export default function EnergyForecastPanel({
  forecast,
  tariff,
}: {
  forecast: EnergyForecast;
  tariff: EnergyTariff;
}) {
  const unitRatePencePerKwh = tariff.unit_rate_minor_per_kwh;
  const standingChargePencePerDay = tariff.standing_charge_minor_per_day;
  const projections = useMemo(
    () => [forecast.home, ...forecast.rooms.filter((room) => room.next_24h_kwh > 0)],
    [forecast],
  );
  const [selectedScopeId, setSelectedScopeId] = useState<string | null>(null);
  const selectedId = selectedScopeId ?? forecast.home.scope_id;
  const [view, setView] = useState<ForecastView>("power");
  const [range, setRange] = useState<ForecastRange>("24h");
  const projection = projections.find((candidate) => candidate.scope_id === selectedId) ?? forecast.home;
  const selectedPoints = forecastPoints(projection, range);
  const powerValues = selectedPoints.flatMap((point) => point.power_w == null ? [] : [point.power_w]);
  const peak = powerValues.length > 0 ? Math.max(...powerValues) : undefined;
  const hasPartialRecordings = selectedPoints.some(
    (point) => point.measured_power_w == null && point.known_power_w != null,
  );
  const missingRecordings = selectedPoints.filter(
    (point) => point.measured_power_w == null
      && point.known_power_w == null
      && point.estimated_power_w == null,
  ).length;
  const missingReasons = recordingReasonLabels(selectedPoints.filter(
    (point) => point.measured_power_w == null
      && point.known_power_w == null
      && point.estimated_power_w == null,
  ).map((point) => ({
    capability_id: projection.scope_id,
    timestamp: point.timestamp,
    value: point.power_w,
    recording_state: point.recording_state,
    missing_reason: point.missing_reason,
    recovered_change: null,
  })));
  const isWholeHome = projection.scope_id === forecast.home.scope_id;
  const appliedStandingCharge = isWholeHome ? standingChargePencePerDay : 0;
  const chartPoints = useMemo(
    () => cumulativeEnergyCostPoints(
        selectedPoints,
        unitRatePencePerKwh,
        appliedStandingCharge,
        tariff.rates,
      ).map((point) => ({
        ...point,
        confidence_band: point.lower_power_w == null || point.upper_power_w == null ? null : [point.lower_power_w, point.upper_power_w],
        recorded_power_w: point.measured_power_w ?? point.known_power_w ?? null,
      })),
    [appliedStandingCharge, selectedPoints, tariff.rates, unitRatePencePerKwh],
  );
  const costForDays = (kwh: number, days: number) => formatEnergyCost(
    kwh,
    unitRatePencePerKwh,
    appliedStandingCharge * days,
    tariff.currency,
  );

  return (
    <section className="panel mb-2.5 min-w-0 overflow-hidden p-0" aria-label="Energy usage forecast">
      <div className="flex flex-wrap items-start justify-between gap-3 border-b border-[var(--separator)] px-4 py-3.5">
        <div className="flex min-w-0 items-start gap-3">
          <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">
            <BrainCircuit className="size-4" />
          </span>
          <div className="min-w-0">
            <h2 className="m-0 text-sm font-semibold">Usage forecast</h2>
            <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Recorded until now, estimated only after now · {rangeLabels[range]}</p>
          </div>
        </div>
        <div className="flex items-center gap-2">
          <div className="energy-forecast-view-toggle" aria-label="Forecast view">
            <button aria-pressed={view === "power"} onClick={() => setView("power")} type="button"><Zap />Power</button>
            <button aria-pressed={view === "cost"} onClick={() => setView("cost")} type="button"><PoundSterling />Cost</button>
          </div>
          <span className={`rounded-full px-2.5 py-1 text-[9px] font-semibold ${projection.confidence === "high" ? "bg-[var(--success-soft)] text-[var(--success)]" : projection.confidence === "medium" ? "bg-[var(--accent-soft)] text-[var(--accent)]" : "bg-[var(--warning-soft)] text-[var(--warning)]"}`}>
            {confidenceLabel(projection)}
          </span>
        </div>
      </div>

      <div className="energy-forecast-filters">
        <label className="energy-forecast-scope">
          <span>Area</span>
          <select aria-label="Forecast area" onChange={(event) => setSelectedScopeId(event.target.value)} value={projection.scope_id}>
            {projections.map((candidate) => (
              <option key={candidate.scope_id} value={candidate.scope_id}>
                {candidate.scope_id === forecast.home.scope_id ? "Whole home" : candidate.name}
              </option>
            ))}
          </select>
        </label>
        <div className="energy-forecast-range" aria-label="Forecast range">
          {(["24h", "7d", "30d"] as const).map((candidate) => (
            <button aria-pressed={range === candidate} key={candidate} onClick={() => setRange(candidate)} type="button">{candidate}</button>
          ))}
        </div>
      </div>

      <div className="grid min-w-0 grid-cols-[minmax(0,1fr)_220px] gap-0 max-[840px]:grid-cols-1">
        <div className="min-w-0 px-3 pb-2 pt-4">
          <div className="mb-2 flex items-center justify-end gap-4 px-2 text-[9px] font-semibold text-[var(--text-muted)]" aria-label="Graph data legend">
            <span className="inline-flex items-center gap-1.5"><i className="size-2 rounded-full bg-[var(--accent)]" />Recorded</span>
            <span className="inline-flex items-center gap-1.5"><i className="size-2 rounded-full bg-[var(--warning)]" />Estimated{view === "power" ? " · expected range shaded" : ""}</span>
            {missingRecordings > 0 && <span className="inline-flex items-center gap-1.5"><i className="h-0 w-3 border-t border-dashed border-[var(--text-muted)]" />Gap · {missingReasons.join(" · ")}</span>}
          </div>
          <div className="h-64 min-w-0" role="img" aria-label={view === "power" ? `Recorded and estimated power for ${projection.name} across ${rangeLabels[range]}` : `Recorded and estimated cost for ${projection.name} across ${rangeLabels[range]}`}>
            <ResponsiveContainer width="100%" height="100%" minWidth={0}>
              <AreaChart data={chartPoints} margin={{ top: 8, right: 12, bottom: 4, left: 0 }}>
                <defs>
                  <linearGradient id="energyRecordedFill" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stopColor="var(--accent)" stopOpacity={0.3} />
                    <stop offset="100%" stopColor="var(--accent)" stopOpacity={0.01} />
                  </linearGradient>
                  <linearGradient id="energyEstimatedFill" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stopColor="var(--warning)" stopOpacity={0.34} />
                    <stop offset="100%" stopColor="var(--warning)" stopOpacity={0.03} />
                  </linearGradient>
                </defs>
                <CartesianGrid stroke="var(--separator)" strokeDasharray="3 5" vertical={false} />
                <XAxis axisLine={false} dataKey="timestamp" minTickGap={34} tick={{ fill: "var(--text-muted)", fontSize: 9 }} tickFormatter={(timestamp) => forecastTick(String(timestamp), range)} tickLine={false} />
                <YAxis axisLine={false} tick={{ fill: "var(--text-muted)", fontSize: 9 }} tickFormatter={(value) => view === "power" ? formatPower(Number(value)) : formatMajorCurrency(Number(value), tariff.currency)} tickLine={false} width={62} />
                <Tooltip content={({ active, label, payload }) => (
                  <ChartTooltip
                    active={active}
                    items={(payload ?? []).filter((entry) => entry.value != null).map((entry) => ({
                      color: entry.color,
                      label: String(entry.name ?? "Value"),
                      value: Array.isArray(entry.value)
                        ? `${formatPower(Number(entry.value[0]))}–${formatPower(Number(entry.value[1]))}`
                        : view === "power"
                        ? formatPower(Number(entry.value))
                        : formatMajorCurrency(Number(entry.value), tariff.currency),
                    }))}
                    footer={view === "power" ? partialCoverageFooter(payload) : undefined}
                    title={label == null ? undefined : new Date(String(label)).toLocaleString([], { weekday: "short", hour: "2-digit", minute: "2-digit" })}
                  />
                )} />
                {view === "power" && <Area connectNulls={false} dataKey="confidence_band" dot={false} fill="var(--warning)" fillOpacity={0.12} isAnimationActive={false} name="Expected range" stroke="none" type="linear" />}
                <Area connectNulls={false} dataKey={view === "power" ? "recorded_power_w" : "recorded_cost_gbp"} dot={false} fill="url(#energyRecordedFill)" isAnimationActive={false} name={view === "power" ? "Recorded" : "Recorded cost"} stroke="var(--accent)" strokeWidth={2.25} type="linear" />
                <Area connectNulls={false} dataKey={view === "power" ? "estimated_power_w" : "estimated_cost_gbp"} dot={false} fill="url(#energyEstimatedFill)" isAnimationActive={false} name={view === "power" ? "Estimated" : "Estimated cost"} stroke="var(--warning)" strokeWidth={2.25} type="linear" />
              </AreaChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="grid content-start gap-3 border-l border-[var(--separator)] bg-[var(--surface-muted)]/45 p-4 max-[840px]:grid-cols-2 max-[840px]:border-l-0 max-[840px]:border-t max-[560px]:grid-cols-1">
          <div className="col-span-full flex items-center gap-2 text-[10px] text-[var(--text-muted)]">
            <Sparkles className="size-3.5 text-[var(--accent)]" />
            <span>{view === "power" ? "Peak expected" : "Rate used"} <b className="text-[var(--text)]">{view === "power" ? peak == null ? "—" : formatPower(peak) : tariff.rates.length > 1 ? "Time of use" : `${unitRatePencePerKwh.toFixed(2)}p/kWh`}</b></span>
          </div>
          <ForecastMetric label="Next 24 hours" value={view === "power" ? formatEnergy(projection.next_24h_kwh) : costForDays(projection.next_24h_kwh, 1)} />
          <ForecastMetric label="Next 7 days" value={view === "power" ? formatEnergy(projection.next_7d_kwh) : costForDays(projection.next_7d_kwh, 7)} />
          <ForecastMetric label="Next 30 days" value={view === "power" ? formatEnergy(projection.next_30d_kwh) : costForDays(projection.next_30d_kwh, 30)} />
          <div className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3">
            <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><CalendarDays className="size-3" /> Learning window</span>
            <b className="mt-1 block text-sm">{projection.learned_days} {projection.learned_days === 1 ? "day" : "days"}</b>
          </div>
          <p className="col-span-full m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">
            {hasPartialRecordings
              ? "The recorded line uses available meters. Unavailable devices remain unknown and are excluded from totals."
              : projection.confidence === "low"
              ? "This forecast is still learning. It blends current demand with the history collected so far."
              : "Predictions use recurring hourly patterns from local energy history."}
          </p>
        </div>
      </div>
    </section>
  );
}

function ForecastMetric({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3">
      <span className="text-[9px] text-[var(--text-muted)]">{label}</span>
      <b className="mt-1 block text-sm">{value}</b>
    </div>
  );
}
