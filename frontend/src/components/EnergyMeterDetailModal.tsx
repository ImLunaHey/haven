import { Activity, AlertTriangle, Cable, Clock3, PoundSterling, TrendingDown, TrendingUp, X, Zap } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { Area, AreaChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { cumulativeEnergyCostPoints, formatEnergy, formatMajorCurrency, formatPower } from "../energy";
import { type EnergyMeterRange, useEnergyMeterDetailQuery } from "../queries/useEnergyMeterDetailQuery";
import { recordingReasonLabels } from "./historyChartData";
import ChartTooltip from "./ChartTooltip";

type ChartView = "power" | "cost";

export default function EnergyMeterDetailModal({ deviceId, name, onClose }: { deviceId: string; name: string; onClose: () => void }) {
  const [range, setRange] = useState<EnergyMeterRange>("24h");
  const [view, setView] = useState<ChartView>("power");
  const detail = useEnergyMeterDetailQuery(deviceId, range);

  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => event.key === "Escape" && onClose();
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [onClose]);

  const chartPoints = useMemo(() => {
    if (!detail.data) return [];
    const points = [...detail.data.points, ...detail.data.forecast].map((point) => ({
      ...point,
      power_w: point.measured_power_w ?? point.estimated_power_w,
      duration_hours: point.duration_minutes / 60,
    }));
    return cumulativeEnergyCostPoints(points, detail.data.unit_rate_minor_per_kwh);
  }, [detail.data]);
  const missingReasons = recordingReasonLabels(detail.data?.points.map((point) => ({
    capability_id: deviceId,
    timestamp: point.timestamp,
    value: point.measured_power_w,
    recording_state: point.recording_state,
    missing_reason: point.missing_reason,
    recovered_change: null,
  })) ?? []);

  return (
    <div className="fixed inset-0 z-60 grid place-items-center p-4 max-sm:items-end max-sm:p-0" role="presentation">
      <button aria-label="Close meter details" className="absolute inset-0 border-0 bg-black/55 backdrop-blur-[3px]" onClick={onClose} type="button" />
      <section aria-labelledby="energy-meter-detail-title" aria-modal="true" className="relative z-1 max-h-[94vh] w-full max-w-4xl overflow-y-auto rounded-2xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-sm:rounded-b-none" role="dialog">
        <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-xl">
          <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-[var(--accent-soft)] text-[var(--accent)]"><Zap className="size-5" /></span>
          <div className="min-w-0 flex-1">
            <h2 className="m-0 truncate text-sm font-semibold" id="energy-meter-detail-title">{detail.data?.name ?? name}</h2>
            <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">{detail.data ? `${detail.data.room_name} · meter history and forecast` : "Loading meter history…"}</p>
          </div>
          <button aria-label="Close" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
        </header>

        {detail.isPending ? (
          <div className="grid min-h-96 place-items-center" aria-label="Loading meter detail"><div className="loading"><span /><span /><span /></div></div>
        ) : detail.isError ? (
          <div className="grid min-h-72 place-items-center p-6 text-center"><div><AlertTriangle className="mx-auto size-6 text-[var(--warning)]" /><h3>Meter history is unavailable</h3><p className="text-xs text-[var(--text-muted)]">{detail.error.message}</p><button className="primary" onClick={() => void detail.refetch()} type="button">Try again</button></div></div>
        ) : detail.data && (
          <div className="grid gap-4 p-5 max-sm:p-4">
            <section className={`flex flex-wrap items-center gap-3 rounded-xl border p-4 ${statusTone(detail.data.status)}`} aria-label="Meter health">
              <Activity className="size-5 shrink-0" />
              <div className="min-w-0 flex-1"><b className="block text-xs capitalize">{detail.data.status}</b><p className="m-0 mt-0.5 text-[10px] opacity-80">{detail.data.status_message}</p></div>
              <strong className="text-2xl">{formatPower(detail.data.current_power_w)}</strong>
            </section>

            <div className="grid grid-cols-4 gap-2 max-[680px]:grid-cols-2" aria-label="Meter statistics">
              <Metric label="Recorded minimum" value={formatOptionalPower(detail.data.statistics.minimum_power_w)} />
              <Metric label="Recorded average" value={formatOptionalPower(detail.data.statistics.average_power_w)} />
              <Metric label="Recorded peak" value={formatOptionalPower(detail.data.statistics.peak_power_w)} />
              <Metric label="Recorded always-on baseline" value={formatOptionalPower(detail.data.statistics.always_on_power_w)} />
            </div>

            <section className="overflow-hidden rounded-xl border border-[var(--separator)]" aria-label="Meter usage graph">
              <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--separator)] px-4 py-3">
                <div><h3 className="m-0 text-xs font-semibold">Recorded and predicted</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Missing recordings remain gaps; estimates begin after now.</p></div>
                <div className="flex items-center gap-2">
                  <div className="energy-forecast-view-toggle" aria-label="Meter graph view">
                    <button aria-pressed={view === "power"} onClick={() => setView("power")} type="button"><Zap />Power</button>
                    <button aria-pressed={view === "cost"} onClick={() => setView("cost")} type="button"><PoundSterling />Cost</button>
                  </div>
                  <div className="energy-forecast-range" aria-label="Meter history range">
                    {(["24h", "7d", "30d"] as const).map((candidate) => <button aria-pressed={range === candidate} key={candidate} onClick={() => setRange(candidate)} type="button">{candidate}</button>)}
                  </div>
                </div>
              </div>
              <div className="flex flex-wrap items-center justify-end gap-4 px-4 pt-3 text-[9px] font-semibold text-[var(--text-muted)]"><span className="inline-flex items-center gap-1.5"><i className="size-2 rounded-full bg-[var(--accent)]" />Recorded</span><span className="inline-flex items-center gap-1.5"><i className="size-2 rounded-full bg-[var(--warning)]" />Predicted</span>{missingReasons.length > 0 && <span className="inline-flex items-center gap-1.5"><i className="h-0 w-3 border-t border-dashed border-[var(--text-muted)]" />Gap · {missingReasons.join(" · ")}</span>}</div>
              <div className="h-72 min-w-0 p-3" role="img" aria-label={`${view === "power" ? "Power" : "Cost"} history for ${detail.data.name}`}>
                <ResponsiveContainer height="100%" minWidth={0} width="100%">
                  <AreaChart data={chartPoints} margin={{ bottom: 4, left: 0, right: 12, top: 8 }}>
                    <defs><linearGradient id="meterRecorded" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="var(--accent)" stopOpacity={0.32} /><stop offset="1" stopColor="var(--accent)" stopOpacity={0.02} /></linearGradient><linearGradient id="meterEstimated" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="var(--warning)" stopOpacity={0.32} /><stop offset="1" stopColor="var(--warning)" stopOpacity={0.02} /></linearGradient></defs>
                    <CartesianGrid stroke="var(--separator)" strokeDasharray="3 5" vertical={false} />
                    <XAxis axisLine={false} dataKey="timestamp" minTickGap={38} tick={{ fill: "var(--text-muted)", fontSize: 9 }} tickFormatter={(value) => tickLabel(String(value), range)} tickLine={false} />
                    <YAxis axisLine={false} tick={{ fill: "var(--text-muted)", fontSize: 9 }} tickFormatter={(value) => view === "power" ? formatPower(Number(value)) : formatMajorCurrency(Number(value), detail.data.currency)} tickLine={false} width={62} />
                    <Tooltip content={({ active, label, payload }) => (
                      <ChartTooltip
                        active={active}
                        items={(payload ?? []).filter((entry) => entry.value != null).map((entry) => ({
                          color: entry.color,
                          label: String(entry.name ?? "Value"),
                          value: view === "power" ? formatPower(Number(entry.value)) : formatMajorCurrency(Number(entry.value), detail.data.currency),
                        }))}
                        title={label == null ? undefined : new Date(String(label)).toLocaleString()}
                      />
                    )} />
                    <Area connectNulls={false} dataKey={view === "power" ? "measured_power_w" : "recorded_cost_gbp"} dot={false} fill="url(#meterRecorded)" isAnimationActive={false} name="Recorded" stroke="var(--accent)" strokeWidth={2.2} type="linear" />
                    <Area connectNulls={false} dataKey={view === "power" ? "estimated_power_w" : "estimated_cost_gbp"} dot={false} fill="url(#meterEstimated)" isAnimationActive={false} name="Predicted" stroke="var(--warning)" strokeWidth={2.2} type="linear" />
                  </AreaChart>
                </ResponsiveContainer>
              </div>
            </section>

            <div className="grid grid-cols-4 gap-2 max-[760px]:grid-cols-2 max-[480px]:grid-cols-1">
              <Metric label={`Recorded energy · ${range}`} value={detail.data.statistics.energy_kwh == null ? "—" : formatEnergy(detail.data.statistics.energy_kwh)} />
              <Metric label="Recorded usage cost" value={formatMinor(detail.data.statistics.usage_cost_minor, detail.data.currency)} />
              <Metric label="Recorded always-on cost · month" value={formatMinor(detail.data.statistics.standby_cost_minor_per_month, detail.data.currency)} />
              <Metric label="Recording coverage" value={`${detail.data.statistics.recorded_coverage_percent.toFixed(0)}%`} />
            </div>

            <section className="grid grid-cols-2 gap-3 max-[680px]:grid-cols-1">
              <div className="rounded-xl bg-[var(--surface-muted)] p-4"><h3 className="m-0 flex items-center gap-2 text-xs"><Clock3 className="size-3.5" />Compared with previous {range}</h3><p className="m-0 mt-2 flex items-center gap-2 text-sm font-semibold">{detail.data.statistics.change_percent == null ? "Still collecting" : <><ChangeIcon value={detail.data.statistics.change_percent} />{Math.abs(detail.data.statistics.change_percent).toFixed(1)}% {detail.data.statistics.change_percent >= 0 ? "higher" : "lower"}</>}</p></div>
              <div className="rounded-xl bg-[var(--surface-muted)] p-4"><h3 className="m-0 flex items-center gap-2 text-xs"><Cable className="size-3.5" />Meter hierarchy</h3><p className="m-0 mt-2 text-[10px] text-[var(--text-muted)]">{detail.data.setup && <>{placementLabel(detail.data.setup.placement)}. </>}{detail.data.parent ? `Included in ${detail.data.parent.name}.` : "Top-level meter."} {detail.data.children.length > 0 ? `Feeds ${detail.data.children.map((child) => child.name).join(", ")}.` : "No downstream meters assigned."}</p>{detail.data.downstream_unmetered_w > 0 && <p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">{formatPower(detail.data.downstream_unmetered_w)} is not separately metered downstream.</p>}</div>
            </section>

            {detail.data.hierarchy_changes.length > 0 && <section><h3 className="m-0 text-xs font-semibold">Wiring history</h3><div className="mt-2 divide-y divide-[var(--separator)] rounded-xl border border-[var(--separator)]">{detail.data.hierarchy_changes.map((change) => <div className="flex justify-between gap-3 px-3 py-2.5 text-[10px]" key={change.recorded_at}><span>{change.parent_device_name ? `Fed by ${change.parent_device_name}` : "Removed from parent"}</span><time className="text-[var(--text-muted)]">{new Date(change.recorded_at).toLocaleString()}</time></div>)}</div></section>}
            {detail.data.setup_changes.length > 0 && <section><h3 className="m-0 text-xs font-semibold">Placement history</h3><div className="mt-2 divide-y divide-[var(--separator)] rounded-xl border border-[var(--separator)]">{detail.data.setup_changes.map((change) => <div className="flex justify-between gap-3 px-3 py-2.5 text-[10px]" key={change.recorded_at}><span>{change.label || placementLabel(change.placement)} · {change.room_name}{change.parent_device_name ? ` · fed by ${change.parent_device_name}` : " · top level"}</span><time className="text-[var(--text-muted)]">{new Date(change.recorded_at).toLocaleString()}</time></div>)}</div></section>}
          </div>
        )}
      </section>
    </div>
  );
}

function Metric({ label, value }: { label: string; value: string }) { return <div className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3"><small className="text-[9px] text-[var(--text-muted)]">{label}</small><b className="mt-1 block text-sm">{value}</b></div>; }
function ChangeIcon({ value }: { value: number }) { return value >= 0 ? <TrendingUp className="size-4 text-[var(--warning)]" /> : <TrendingDown className="size-4 text-[var(--success)]" />; }
function statusTone(status: string) { return status === "live" ? "border-[var(--success)]/25 bg-[var(--success-soft)] text-[var(--success)]" : status === "unusual" ? "border-[var(--warning)]/30 bg-[var(--warning-soft)] text-[var(--warning)]" : "border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]"; }
function formatOptionalPower(value: number | null) { return value == null ? "—" : formatPower(value); }
function formatMinor(value: number | null, currency: string) { return value == null ? "—" : formatMajorCurrency(value / 100, currency); }
function tickLabel(timestamp: string, range: EnergyMeterRange) { const date = new Date(timestamp); return range === "24h" ? date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) : date.toLocaleDateString([], { day: "numeric", month: "short" }); }
function placementLabel(value: string) { return value === "whole_home" ? "Whole-home meter" : value === "panel" ? "Panel meter" : value === "circuit" ? "Circuit or power-board meter" : "Appliance meter"; }
