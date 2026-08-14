import { BellRing, CheckCircle2, ChevronDown, CircleGauge, TriangleAlert } from "lucide-react";
import type { EnergyForecast, EnergyMeterTopology, EnergyTariff, EnergyTariffSettings } from "../types";
import { formatMajorCurrency } from "../energy";

export default function EnergyInsightsPanel({ topology, forecast, tariff, settings }: { topology: EnergyMeterTopology; forecast?: EnergyForecast; tariff: EnergyTariff; settings?: EnergyTariffSettings }) {
  const projectedMinor = forecast ? forecast.home.next_30d_kwh * averageFutureRate(tariff) + tariff.standing_charge_minor_per_day * 30 : null;
  const budget = settings?.monthly_budget_pence ?? null;
  const budgetPercent = budget && projectedMinor != null ? projectedMinor / budget * 100 : null;
  const alerts = topology.coverage.issues.filter((issue) => issue.severity !== "info").map((issue) => ({ title: issue.title, detail: issue.detail, critical: issue.severity === "critical" }));
  if (budgetPercent != null && budgetPercent >= 80) alerts.unshift({
    title: budgetPercent >= 100 ? "Monthly budget is projected to be exceeded" : "Monthly budget is getting close",
    detail: `${formatMajorCurrency((projectedMinor ?? 0) / 100, tariff.currency)} projected against ${formatMajorCurrency((budget ?? 0) / 100, tariff.currency)} budget.`,
    critical: budgetPercent >= 100,
  });
  if (forecast?.home.confidence === "low") alerts.push({ title: "Forecast is still learning", detail: "Confidence will improve as complete weekday and weekend recordings accumulate.", critical: false });

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] mb-2.5 overflow-hidden p-0" aria-label="Energy alerts and budget">
      <details className="energy-disclosure [&>summary]:[list-style:none] [&>summary::-webkit-details-marker]:[display:none] [&[open]>summary_.energy-disclosure-action_svg]:[transform:rotate(180deg)] [&[open]>summary_.energy-disclosure-chevron]:[transform:rotate(180deg)]">
        <summary aria-label="Review energy alerts and budget" className="energy-disclosure-summary [display:flex] [min-height:54px] [align-items:center] [gap:12px] [padding:12px_16px] [cursor:pointer] [&:hover]:[background:var(--surface-muted)] px-4 py-3.5">
          <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><BellRing className="size-4" /></span>
          <span className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold">Energy watch</h2><small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">Budget, recording health and unusual data conditions.</small></span>
          <span className="hidden text-right min-[620px]:block"><small className="block text-[8px] uppercase tracking-wide text-[var(--text-muted)]">30-day projection</small><b className="mt-0.5 block text-sm">{projectedMinor == null ? "—" : formatMajorCurrency(projectedMinor / 100, tariff.currency)}</b></span>
          {alerts.length === 0 ? <span className="inline-flex items-center gap-1 rounded-full bg-[var(--success-soft)] px-2.5 py-1 text-[9px] font-semibold text-[var(--success)]"><CheckCircle2 className="size-3" />All clear</span> : <span className="rounded-full bg-[var(--warning-soft)] px-2.5 py-1 text-[9px] font-semibold text-[var(--warning)]">{alerts.length} {alerts.length === 1 ? "alert" : "alerts"}</span>}
          <ChevronDown className="energy-disclosure-chevron [width:14px] [height:14px] [transition:transform_160ms_ease]" />
        </summary>
        <div className="grid grid-cols-[220px_minmax(0,1fr)] border-t border-[var(--separator)] max-[700px]:grid-cols-1">
          <div className="border-r border-[var(--separator)] p-4 max-[700px]:border-b max-[700px]:border-r-0">
            <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><CircleGauge className="size-3.5" />30-day projection</span>
            <b className="mt-1 block text-xl">{projectedMinor == null ? "—" : formatMajorCurrency(projectedMinor / 100, tariff.currency)}</b>
            {budget ? <><div className="mt-3 h-1.5 overflow-hidden rounded-full bg-[var(--surface-muted)]"><span className={`block h-full rounded-full ${budgetPercent != null && budgetPercent >= 100 ? "bg-[var(--danger)]" : budgetPercent != null && budgetPercent >= 80 ? "bg-[var(--warning)]" : "bg-[var(--success)]"}`} style={{ width: `${Math.min(100, budgetPercent ?? 0)}%` }} /></div><small className="mt-1 block text-[8px] text-[var(--text-muted)]">{budgetPercent?.toFixed(0)}% of {formatMajorCurrency(budget / 100, tariff.currency)} budget</small></> : <small className="mt-2 block text-[8px] leading-relaxed text-[var(--text-muted)]">Set a monthly budget in Energy plan to enable early warnings.</small>}
          </div>
          <div className="grid content-start gap-2 p-4">
            {alerts.length === 0 ? <p className="m-0 text-[10px] text-[var(--text-muted)]">Meters are recording normally and the current forecast is within budget.</p> : alerts.slice(0, 5).map((alert, index) => <div className="flex items-start gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)]/35 px-3 py-2" key={`${alert.title}-${index}`}><TriangleAlert className={`mt-0.5 size-3.5 shrink-0 ${alert.critical ? "text-[var(--danger)]" : "text-[var(--warning)]"}`} /><span><b className="block text-[9px]">{alert.title}</b><small className="block text-[8px] leading-relaxed text-[var(--text-muted)]">{alert.detail}</small></span></div>)}
          </div>
        </div>
      </details>
    </section>
  );
}

function averageFutureRate(tariff: EnergyTariff) {
  const now = Date.now();
  const future = tariff.rates.filter((rate) => new Date(rate.ends_at).getTime() > now);
  if (future.length === 0) return tariff.unit_rate_minor_per_kwh;
  const weighted = future.reduce((total, rate) => {
    const start = Math.max(now, new Date(rate.starts_at).getTime());
    const duration = Math.max(0, new Date(rate.ends_at).getTime() - start);
    return { cost: total.cost + rate.unit_rate_minor_per_kwh * duration, duration: total.duration + duration };
  }, { cost: 0, duration: 0 });
  return weighted.duration > 0 ? weighted.cost / weighted.duration : tariff.unit_rate_minor_per_kwh;
}
