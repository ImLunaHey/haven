import { ChevronDown, CircleDollarSign, Save, Settings2 } from "lucide-react";
import { useCallback, useEffect, useMemo, useReducer, type FormEvent } from "react";
import type { EnergyTariff, EnergyTariffProvider, EnergyTariffSchedulePeriod, EnergyTariffSettings } from "../types";
import { formatEnergyCost, formatMajorCurrency } from "../energy";
import { useUpdateEnergyTariffSettings } from "../queries/useUpdateEnergyTariffSettings";
import EnergyTariffScheduleEditor from "./EnergyTariffScheduleEditor";
import TimeSeriesChart from "./TimeSeriesChart";

type TariffDraft = {
  provider: string;
  rate: string;
  standingCharge: string;
  monthlyBudget: string;
  scheduledRates: EnergyTariffSchedulePeriod[];
};

const emptyTariffDraft: TariffDraft = { provider: "", rate: "", standingCharge: "", monthlyBudget: "", scheduledRates: [] };

function tariffDraft(settings: EnergyTariffSettings): TariffDraft {
  return {
    provider: settings.provider ?? "",
    rate: settings.unit_rate_pence_per_kwh?.toString() ?? "",
    standingCharge: settings.standing_charge_pence_per_day?.toString() ?? "",
    monthlyBudget: settings.monthly_budget_pence == null ? "" : (settings.monthly_budget_pence / 100).toString(),
    scheduledRates: settings.scheduled_rates,
  };
}

export default function EnergyTariffPanel({
  settings,
  tariff,
  providers,
  energyTodayKwh,
  forecastNext24hKwh,
}: {
  settings?: EnergyTariffSettings;
  tariff: EnergyTariff;
  providers: EnergyTariffProvider[];
  energyTodayKwh: number | null;
  forecastNext24hKwh?: number;
}) {
  const update = useUpdateEnergyTariffSettings();
  const [draft, updateDraft] = useReducer(
    (current: TariffDraft, patch: Partial<TariffDraft>) => ({ ...current, ...patch }),
    emptyTariffDraft,
  );
  const { provider, rate, standingCharge, monthlyBudget, scheduledRates } = draft;

  useEffect(() => {
    if (!settings) return;
    updateDraft(tariffDraft(settings));
  }, [settings]);

  const parsedRate = rate.trim() === "" ? null : Number(rate);
  const validRate = parsedRate == null || (Number.isFinite(parsedRate) && parsedRate >= 0 && parsedRate <= 1_000);
  const parsedStandingCharge = standingCharge.trim() === "" ? null : Number(standingCharge);
  const parsedBudget = monthlyBudget.trim() === "" ? null : Number(monthlyBudget) * 100;
  const scheduleValid = scheduledRates.every((period) => period.label.trim() && period.start_minute !== period.end_minute && Number.isFinite(period.unit_rate_minor_per_kwh) && period.unit_rate_minor_per_kwh >= 0 && period.unit_rate_minor_per_kwh <= 1_000);
  const formValid = validRate && scheduleValid && (parsedStandingCharge == null || (Number.isFinite(parsedStandingCharge) && parsedStandingCharge >= 0)) && (parsedBudget == null || (Number.isFinite(parsedBudget) && parsedBudget >= 0));
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (!formValid) return;
    update.mutate({
      provider: provider || null,
      unit_rate_pence_per_kwh: parsedRate,
      standing_charge_pence_per_day: parsedStandingCharge,
      monthly_budget_pence: parsedBudget,
      scheduled_rates: scheduledRates,
    });
  };
  const estimatedToday = energyTodayKwh == null ? "—" : formatEnergyCost(
      energyTodayKwh,
      tariff.unit_rate_minor_per_kwh,
      tariff.standing_charge_minor_per_day,
      tariff.currency,
    );
  const estimatedNext24Hours = forecastNext24hKwh == null
    ? "—"
    : formatEnergyCost(
      forecastNext24hKwh,
      tariff.unit_rate_minor_per_kwh,
      tariff.standing_charge_minor_per_day,
      tariff.currency,
    );
  const graphPoints = useMemo(() => {
    const points = tariff.rates.flatMap((item, index) => {
      const point = {
        timestamp: item.starts_at,
        live: item.estimated ? null : item.unit_rate_minor_per_kwh,
        estimated: item.estimated ? item.unit_rate_minor_per_kwh : null,
      };
      if (index !== tariff.rates.length - 1) return [point];
      return [point, { ...point, timestamp: item.ends_at }];
    });
    return points;
  }, [tariff.rates]);
  const chartSeries = useMemo(() => [
    {
      id: "live",
      label: "Provider rate",
      color: "var(--accent)",
      curve: "step-after" as const,
      data: graphPoints.map((point) => ({ id: `live-${point.timestamp}`, timestamp: new Date(point.timestamp), value: point.live })),
    },
    {
      id: "estimated",
      label: "Estimated rate",
      color: "var(--warning)",
      curve: "step-after" as const,
      dashed: true,
      data: graphPoints.map((point) => ({ id: `estimated-${point.timestamp}`, timestamp: new Date(point.timestamp), value: point.estimated })),
    },
  ], [graphPoints]);
  const connectedProviders = providers.filter((item) => !["manual", "price_cap"].includes(item.id));
  const legacyProvider = settings?.provider && !connectedProviders.some((item) => item.id === settings.provider)
    ? settings.provider
    : null;
  const minorUnit = tariff.currency === "GBP"
    ? "p"
    : ["AUD", "EUR"].includes(tariff.currency) ? "c" : `${tariff.currency} minor`;
  const rateUnit = `${minorUnit}/kWh`;
  const formatChartTime = useCallback((timestamp: Date) => timestamp.toLocaleString([], { day: "numeric", hour: "2-digit" }), []);
  const formatChartRate = useCallback((value: number) => `${value.toFixed(2)} ${rateUnit}`, [rateUnit]);
  const inputClass = "min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]";

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] energy-tariff-panel [overflow:hidden] [margin-bottom:10px] [padding:0] max-[900px]:[width:100%]" aria-label="Energy tariff">
      <div className="flex min-w-0 items-start gap-3 border-b border-[var(--separator)] px-4 py-3.5">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><CircleDollarSign className="size-4" /></span>
        <div className="min-w-0 flex-1">
          <h2 className="m-0 text-sm font-semibold">Energy plan</h2>
          <p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Current prices, projected costs and the assumptions behind them.</p>
        </div>
        <span className={`rounded-full px-2.5 py-1 text-[9px] ${tariff.estimated ? "bg-[var(--warning-soft)] text-[var(--warning)]" : "bg-[var(--accent-soft)] text-[var(--accent)]"}`}>{tariff.kind === "price_cap" ? "Price cap fallback" : tariff.estimated ? "Estimate" : "Live tariff"}</span>
      </div>
      <div className={`energy-tariff-costs [display:grid] [grid-template-columns:repeat(3,minmax(0,1fr))] [overflow:hidden] [border:1px_solid_var(--separator)] [border-radius:9px] [background:var(--surface-muted)] [margin:16px_16px_0] [&.cap-fallback]:[grid-template-columns:repeat(2,minmax(0,1fr))] [&.cap-fallback_span:nth-child(odd)]:[border-left:0] [&.cap-fallback_span:nth-child(n+3)]:[border-top:1px_solid_var(--separator)] [&_span]:[min-width:0] [&_span]:[padding:10px] [&_span]:[border-left:1px_solid_var(--separator)] [&_span:first-child]:[border-left:0] [&_small]:[display:block] [&_small]:[overflow:hidden] [&_small]:[text-overflow:ellipsis] [&_small]:[white-space:nowrap] [&_b]:[display:block] [&_b]:[overflow:hidden] [&_b]:[text-overflow:ellipsis] [&_b]:[white-space:nowrap] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:8px] [&_b]:[margin-top:4px] [&_b]:[font-size:11px]${tariff.estimated ? " cap-fallback" : ""}`}>
        <span><small>{tariff.kind === "price_cap" ? "Price cap · Jul–Sep 2026" : tariff.provider_name}</small><b>{tariff.unit_rate_minor_per_kwh.toFixed(2)}{rateUnit}</b></span>
        {tariff.standing_charge_minor_per_day > 0 && <span><small>Standing charge</small><b>{tariff.standing_charge_minor_per_day.toFixed(2)}{minorUnit}/day</b></span>}
        <span><small>Recorded today</small><b>{estimatedToday}</b></span>
        <span><small>Next 24 hours</small><b>{estimatedNext24Hours}</b></span>
      </div>
      <div className="energy-tariff-chart [height:144px] [min-width:0] [margin:8px_16px_0]">
        <TimeSeriesChart ariaLabel="Electricity price timeline" ariaDescription={`Provider and estimated prices in ${rateUnit}.`} formatX={formatChartTime} formatY={formatChartRate} height={180} series={chartSeries} />
      </div>
      <div className="flex justify-between px-4 pb-3 text-[9px] text-[var(--text-muted)]"><span>Live prices use blue; assumptions use the estimate colour.</span><span>{formatMajorCurrency(tariff.unit_rate_minor_per_kwh / 100, tariff.currency)}/kWh</span></div>
      <details className="energy-disclosure [&>summary]:[list-style:none] [&>summary::-webkit-details-marker]:[display:none] [&[open]>summary_.energy-disclosure-action_svg]:[transform:rotate(180deg)] [&[open]>summary_.energy-disclosure-chevron]:[transform:rotate(180deg)] border-t border-[var(--separator)]">
        <summary aria-label="Edit tariff and budget" className="energy-disclosure-summary [display:flex] [min-height:54px] [align-items:center] [gap:12px] [padding:12px_16px] [cursor:pointer] [&:hover]:[background:var(--surface-muted)]">
          <Settings2 className="size-4 text-[var(--accent)]" />
          <span className="min-w-0 flex-1"><b className="block text-[10px]">Edit tariff and budget</b><small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">Provider, fixed prices, standing charge, budget and time-of-use periods.</small></span>
          <span className="energy-disclosure-action [display:inline-flex] [align-items:center] [gap:6px] [color:var(--text-muted)] [font-size:9px] [font-weight:600] [&_svg]:[width:14px] [&_svg]:[height:14px] [&_svg]:[transition:transform_160ms_ease] max-[720px]:[font-size:0]">Edit plan <ChevronDown /></span>
        </summary>
        <form className="energy-tariff-form [display:grid] [grid-template-columns:repeat(4,minmax(120px,1fr))] [align-items:end] [gap:8px] [padding:16px] [&_label]:[display:grid] [&_label]:[gap:5px] [&_label]:[color:var(--text-muted)] [&_label]:[font-size:9px] [&_label]:[font-weight:600] max-[900px]:[grid-template-columns:repeat(2,minmax(0,1fr))] max-[720px]:[grid-template-columns:minmax(0,1fr)] border-t border-[var(--separator)]" onSubmit={submit}>
          <label htmlFor="energy-provider">Power provider
            <input aria-label="Power provider" className={inputClass} id="energy-provider" list="energy-provider-options" maxLength={120} onChange={(event) => updateDraft({ provider: event.target.value })} placeholder="UK price cap fallback" value={provider} />
          </label>
          <datalist id="energy-provider-options">
            {legacyProvider && <option value={legacyProvider}>{legacyProvider}</option>}
            {connectedProviders.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}
          </datalist>
          <label htmlFor="energy-unit-rate">Unit rate (p/kWh)<input aria-label="Unit rate (p/kWh)" className={inputClass} id="energy-unit-rate" inputMode="decimal" max="1000" min="0" onChange={(event) => updateDraft({ rate: event.target.value })} placeholder="Use live provider rate" step="0.01" type="number" value={rate} /></label>
          <label htmlFor="energy-standing-charge">Standing charge (p/day)<input aria-label="Standing charge (p/day)" className={inputClass} id="energy-standing-charge" min="0" onChange={(event) => updateDraft({ standingCharge: event.target.value })} placeholder="Use cap fallback" step="0.01" type="number" value={standingCharge} /></label>
          <label htmlFor="energy-monthly-budget">Monthly budget (£)<input aria-label="Monthly budget (£)" className={inputClass} id="energy-monthly-budget" min="0" onChange={(event) => updateDraft({ monthlyBudget: event.target.value })} placeholder="Optional" step="1" type="number" value={monthlyBudget} /></label>
          <EnergyTariffScheduleEditor inputClass={inputClass} onChange={(scheduledRates) => updateDraft({ scheduledRates })} periods={scheduledRates} />
          {connectedProviders.length === 0 && <p className="col-span-full m-0 text-[9px] text-[var(--text-muted)]">No live tariff source is configured. Enter a fixed or scheduled price here, or Haven will use the price cap.</p>}
          <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] energy-tariff-save [display:inline-flex] [min-height:40px] [align-items:center] [justify-content:center] [gap:6px] [padding-inline:14px] [white-space:nowrap]" disabled={update.isPending || !settings || !formValid} type="submit"><Save className="size-3.5" />{update.isPending ? "Saving…" : update.isSuccess ? "Saved" : "Save plan"}</button>
        </form>
      </details>
      {tariff.status && <p className="m-0 mt-2 text-[10px] text-[var(--warning)]" role="status">{tariff.status}</p>}
      {update.isError && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    </section>
  );
}
