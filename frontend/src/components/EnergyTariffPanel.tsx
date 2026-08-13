import { ChevronDown, CircleDollarSign, Save, Settings2 } from "lucide-react";
import { useEffect, useMemo, useState, type FormEvent } from "react";
import { Line, LineChart, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import type { EnergyTariff, EnergyTariffProvider, EnergyTariffSchedulePeriod, EnergyTariffSettings } from "../types";
import { formatEnergyCost, formatMajorCurrency } from "../energy";
import { useUpdateEnergyTariffSettings } from "../queries/useUpdateEnergyTariffSettings";
import EnergyTariffScheduleEditor from "./EnergyTariffScheduleEditor";
import ChartTooltip from "./ChartTooltip";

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
  const [provider, setProvider] = useState("");
  const [rate, setRate] = useState("");
  const [standingCharge, setStandingCharge] = useState("");
  const [monthlyBudget, setMonthlyBudget] = useState("");
  const [scheduledRates, setScheduledRates] = useState<EnergyTariffSchedulePeriod[]>([]);

  useEffect(() => {
    if (!settings) return;
    setProvider(settings.provider ?? "");
    setRate(settings.unit_rate_pence_per_kwh?.toString() ?? "");
    setStandingCharge(settings.standing_charge_pence_per_day?.toString() ?? "");
    setMonthlyBudget(settings.monthly_budget_pence == null ? "" : (settings.monthly_budget_pence / 100).toString());
    setScheduledRates(settings.scheduled_rates);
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
  const connectedProviders = providers.filter((item) => !["manual", "price_cap"].includes(item.id));
  const legacyProvider = settings?.provider && !connectedProviders.some((item) => item.id === settings.provider)
    ? settings.provider
    : null;
  const minorUnit = tariff.currency === "GBP"
    ? "p"
    : ["AUD", "EUR"].includes(tariff.currency) ? "c" : `${tariff.currency} minor`;
  const rateUnit = `${minorUnit}/kWh`;
  const inputClass = "min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[10px] text-[var(--text)] outline-none focus:border-[var(--accent)]";

  return (
    <section className="panel energy-tariff-panel" aria-label="Energy tariff">
      <div className="flex min-w-0 items-start gap-3 border-b border-[var(--separator)] px-4 py-3.5">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><CircleDollarSign className="size-4" /></span>
        <div className="min-w-0 flex-1">
          <h2 className="m-0 text-sm font-semibold">Energy plan</h2>
          <p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Current prices, projected costs and the assumptions behind them.</p>
        </div>
        <span className={`rounded-full px-2.5 py-1 text-[9px] ${tariff.estimated ? "bg-[var(--warning-soft)] text-[var(--warning)]" : "bg-[var(--accent-soft)] text-[var(--accent)]"}`}>{tariff.kind === "price_cap" ? "Price cap fallback" : tariff.estimated ? "Estimate" : "Live tariff"}</span>
      </div>
      <div className={`energy-tariff-costs${tariff.estimated ? " cap-fallback" : ""}`}>
        <span><small>{tariff.kind === "price_cap" ? "Price cap · Jul–Sep 2026" : tariff.provider_name}</small><b>{tariff.unit_rate_minor_per_kwh.toFixed(2)}{rateUnit}</b></span>
        {tariff.standing_charge_minor_per_day > 0 && <span><small>Standing charge</small><b>{tariff.standing_charge_minor_per_day.toFixed(2)}{minorUnit}/day</b></span>}
        <span><small>Recorded today</small><b>{estimatedToday}</b></span>
        <span><small>Next 24 hours</small><b>{estimatedNext24Hours}</b></span>
      </div>
      <div className="energy-tariff-chart" role="img" aria-label="Electricity price timeline">
        <ResponsiveContainer height="100%" minWidth={0} width="100%">
          <LineChart data={graphPoints} margin={{ bottom: 0, left: 0, right: 12, top: 8 }}>
            <XAxis axisLine={false} dataKey="timestamp" minTickGap={38} tick={{ fill: "var(--text-muted)", fontSize: 9 }} tickFormatter={(value) => new Date(String(value)).toLocaleString([], { day: "numeric", hour: "2-digit" })} tickLine={false} />
            <YAxis axisLine={false} domain={["auto", "auto"]} tick={{ fill: "var(--text-muted)", fontSize: 9 }} tickFormatter={(value) => `${Number(value).toFixed(1)}`} tickLine={false} width={34} />
            <Tooltip content={({ active, label, payload }) => (
              <ChartTooltip
                active={active}
                items={(payload ?? []).filter((entry) => entry.value != null).map((entry) => ({
                  color: entry.color,
                  label: String(entry.name ?? "Rate"),
                  value: `${Number(entry.value).toFixed(2)} ${rateUnit}`,
                }))}
                title={label == null ? undefined : new Date(String(label)).toLocaleString()}
              />
            )} />
            <Line connectNulls={false} dataKey="live" dot={false} isAnimationActive={false} name="Provider rate" stroke="var(--accent)" strokeWidth={2.25} type="stepAfter" />
            <Line connectNulls={false} dataKey="estimated" dot={false} isAnimationActive={false} name="Estimated rate" stroke="var(--warning)" strokeDasharray="5 4" strokeWidth={2.25} type="stepAfter" />
          </LineChart>
        </ResponsiveContainer>
      </div>
      <div className="flex justify-between px-4 pb-3 text-[9px] text-[var(--text-muted)]"><span>Live prices use blue; assumptions use the estimate colour.</span><span>{formatMajorCurrency(tariff.unit_rate_minor_per_kwh / 100, tariff.currency)}/kWh</span></div>
      <details className="energy-disclosure border-t border-[var(--separator)]">
        <summary aria-label="Edit tariff and budget" className="energy-disclosure-summary">
          <Settings2 className="size-4 text-[var(--accent)]" />
          <span className="min-w-0 flex-1"><b className="block text-[10px]">Edit tariff and budget</b><small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">Provider, fixed prices, standing charge, budget and time-of-use periods.</small></span>
          <span className="energy-disclosure-action">Edit plan <ChevronDown /></span>
        </summary>
        <form className="energy-tariff-form border-t border-[var(--separator)]" onSubmit={submit}>
          <label htmlFor="energy-provider">Power provider
            <input aria-label="Power provider" className={inputClass} id="energy-provider" list="energy-provider-options" maxLength={120} onChange={(event) => setProvider(event.target.value)} placeholder="UK price cap fallback" value={provider} />
          </label>
          <datalist id="energy-provider-options">
            {legacyProvider && <option value={legacyProvider}>{legacyProvider}</option>}
            {connectedProviders.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}
          </datalist>
          <label htmlFor="energy-unit-rate">Unit rate (p/kWh)<input aria-label="Unit rate (p/kWh)" className={inputClass} id="energy-unit-rate" inputMode="decimal" max="1000" min="0" onChange={(event) => setRate(event.target.value)} placeholder="Use live provider rate" step="0.01" type="number" value={rate} /></label>
          <label htmlFor="energy-standing-charge">Standing charge (p/day)<input aria-label="Standing charge (p/day)" className={inputClass} id="energy-standing-charge" min="0" onChange={(event) => setStandingCharge(event.target.value)} placeholder="Use cap fallback" step="0.01" type="number" value={standingCharge} /></label>
          <label htmlFor="energy-monthly-budget">Monthly budget (£)<input aria-label="Monthly budget (£)" className={inputClass} id="energy-monthly-budget" min="0" onChange={(event) => setMonthlyBudget(event.target.value)} placeholder="Optional" step="1" type="number" value={monthlyBudget} /></label>
          <EnergyTariffScheduleEditor inputClass={inputClass} onChange={setScheduledRates} periods={scheduledRates} />
          {connectedProviders.length === 0 && <p className="col-span-full m-0 text-[9px] text-[var(--text-muted)]">No live tariff source is configured. Enter a fixed or scheduled price here, or Haven will use the price cap.</p>}
          <button className="primary energy-tariff-save" disabled={update.isPending || !settings || !formValid} type="submit"><Save className="size-3.5" />{update.isPending ? "Saving…" : update.isSuccess ? "Saved" : "Save plan"}</button>
        </form>
      </details>
      {tariff.status && <p className="m-0 mt-2 text-[10px] text-[var(--warning)]" role="status">{tariff.status}</p>}
      {update.isError && <p className="m-0 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    </section>
  );
}
