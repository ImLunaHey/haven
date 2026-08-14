import { useCallback, useMemo, useState } from "react";
import { BrainCircuit, CalendarDays, PoundSterling, Sparkles, Zap } from "lucide-react";
import type { EnergyForecast, EnergyProjection, EnergyTariff } from "../types";
import { cumulativeEnergyCostPoints, forecastValuesWithRecordedHandoff, formatEnergy, formatEnergyCost, formatMajorCurrency, formatPower } from "../energy";
import { recordingReasonLabels } from "./historyChartData";
import TimeSeriesChart from "./TimeSeriesChart";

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
      ),
    [appliedStandingCharge, selectedPoints, tariff.rates, unitRatePencePerKwh],
  );
  const chartSeries = useMemo(() => {
    const estimatedValues = forecastValuesWithRecordedHandoff(
      chartPoints,
      (point) => view === "power" ? point.recorded_power_w : point.recorded_cost_gbp,
      (point) => view === "power" ? point.estimated_power_w : point.estimated_cost_gbp,
    );
    return [
      ...(view === "power" ? [{
        id: "expected-range",
        label: "Expected range",
        color: "var(--warning)",
        interval: true,
        fillOpacity: 0.12,
        data: chartPoints.map((point) => ({ id: `range-${point.timestamp}`, timestamp: new Date(point.timestamp), value: null, lower: point.lower_power_w, upper: point.upper_power_w })),
      }] : []),
      {
        id: "recorded",
        label: view === "power" ? "Recorded" : "Recorded cost",
        color: "var(--accent)",
        area: true,
        data: chartPoints.map((point) => ({
          id: `recorded-${point.timestamp}`,
          timestamp: new Date(point.timestamp),
          value: view === "power" ? point.recorded_power_w : point.recorded_cost_gbp,
          detail: view === "power" && point.known_power_w != null && point.recorded_coverage_percent != null
            ? `${formatPower(point.recorded_power_w ?? 0)} · ${point.recorded_coverage_percent.toFixed(0)}% meter coverage`
            : undefined,
        })),
      },
      {
        id: "estimated",
        label: view === "power" ? "Estimated" : "Estimated cost",
        color: "var(--warning)",
        area: true,
        data: chartPoints.map((point, index) => ({
          id: `estimated-${point.timestamp}`,
          timestamp: new Date(point.timestamp),
          tooltip: !estimatedValues[index].handoff,
          value: estimatedValues[index].value,
        })),
      },
    ];
  }, [chartPoints, view]);
  const formatChartTime = useCallback((timestamp: Date) => forecastTick(timestamp.toISOString(), range), [range]);
  const formatChartValue = useCallback((value: number) => view === "power" ? formatPower(value) : formatMajorCurrency(value, tariff.currency), [tariff.currency, view]);
  const costForDays = (kwh: number, days: number) => formatEnergyCost(
    kwh,
    unitRatePencePerKwh,
    appliedStandingCharge * days,
    tariff.currency,
  );

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] mb-2.5 min-w-0 overflow-hidden p-0" aria-label="Energy usage forecast">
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
          <div className="energy-forecast-view-toggle [display:flex] [gap:2px] [padding:2px] [border:1px_solid_var(--separator)] [border-radius:7px] [background:var(--surface-muted)] [&_button]:[display:inline-flex] [&_button]:[align-items:center] [&_button]:[gap:4px] [&_button]:[padding:4px_7px] [&_button]:[border:0] [&_button]:[border-radius:5px] [&_button]:[color:var(--text-muted)] [&_button]:[background:transparent] [&_button]:[font-size:9px] [&_button]:[font-weight:650] [&_button[aria-pressed=true]]:[color:var(--text)] [&_button[aria-pressed=true]]:[background:var(--surface)] [&_button[aria-pressed=true]]:[box-shadow:0_1px_2px_rgb(0_0_0_/_.12)] [&_svg]:[width:11px] [&_svg]:[height:11px]" aria-label="Forecast view">
            <button aria-pressed={view === "power"} onClick={() => setView("power")} type="button"><Zap />Power</button>
            <button aria-pressed={view === "cost"} onClick={() => setView("cost")} type="button"><PoundSterling />Cost</button>
          </div>
          <span className={`rounded-full px-2.5 py-1 text-[9px] font-semibold ${projection.confidence === "high" ? "bg-[var(--success-soft)] text-[var(--success)]" : projection.confidence === "medium" ? "bg-[var(--accent-soft)] text-[var(--accent)]" : "bg-[var(--warning-soft)] text-[var(--warning)]"}`}>
            {confidenceLabel(projection)}
          </span>
        </div>
      </div>

      <div className="energy-forecast-filters [display:flex] [min-width:0] [align-items:center] [justify-content:space-between] [gap:10px] [padding:8px_16px] [border-bottom:1px_solid_var(--separator)] max-[720px]:[align-items:center]">
        <label className="energy-forecast-scope [display:flex] [min-width:0] [align-items:center] [gap:8px] [color:var(--text-muted)] [font-size:9px] [font-weight:650] [&_select]:[width:min(220px,44vw)] [&_select]:[min-height:30px] [&_select]:[padding:4px_28px_4px_9px] [&_select]:[border:1px_solid_var(--separator)] [&_select]:[border-radius:7px] [&_select]:[color:var(--text)] [&_select]:[background:var(--surface-muted)] [&_select]:[font:inherit] [&_select]:[font-size:10px] [&_select]:[outline:none] [&_select:focus-visible]:[border-color:var(--accent)] [&_select:focus-visible]:[box-shadow:0_0_0_2px_color-mix(in_srgb,var(--accent)_20%,transparent)] max-[720px]:[&_select]:[width:min(190px,48vw)]">
          <span>Area</span>
          <select aria-label="Forecast area" onChange={(event) => setSelectedScopeId(event.target.value)} value={projection.scope_id}>
            {projections.map((candidate) => (
              <option key={candidate.scope_id} value={candidate.scope_id}>
                {candidate.scope_id === forecast.home.scope_id ? "Whole home" : candidate.name}
              </option>
            ))}
          </select>
        </label>
        <div className="energy-forecast-range [display:flex] [flex-shrink:0] [gap:2px] [padding:2px] [border:1px_solid_var(--separator)] [border-radius:7px] [background:var(--surface-muted)] [&_button]:[min-width:34px] [&_button]:[padding:4px_7px] [&_button]:[border:0] [&_button]:[border-radius:5px] [&_button]:[color:var(--text-muted)] [&_button]:[background:transparent] [&_button]:[font-size:9px] [&_button]:[font-weight:650] [&_button[aria-pressed=true]]:[color:white] [&_button[aria-pressed=true]]:[background:var(--accent)]" aria-label="Forecast range">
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
          <div className="h-64 min-w-0">
            <TimeSeriesChart ariaLabel={view === "power" ? `Recorded and estimated power for ${projection.name} across ${rangeLabels[range]}` : `Recorded and estimated cost for ${projection.name} across ${rangeLabels[range]}`} ariaDescription="Recorded values remain distinct from forecast values and confidence ranges." formatX={formatChartTime} formatY={formatChartValue} height={256} series={chartSeries} />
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
