import { Activity, BatteryCharging, HousePlug, Sun, UtilityPole, Zap } from "lucide-react";
import { useState } from "react";
import EnergyForecastPanel from "../components/EnergyForecastPanel";
import EnergySourceCard from "../components/EnergySourceCard";
import EnergySourceDetails, { type EnergyPanel } from "../components/EnergySourceDetails";
import EnergyUsagePanel from "../components/EnergyUsagePanel";
import EnergyTariffPanel from "../components/EnergyTariffPanel";
import EnergyMeterSetupPanel from "../components/EnergyMeterSetupPanel";
import EnergyPanelDashboard from "../components/EnergyPanelDashboard";
import EnergyInsightsPanel from "../components/EnergyInsightsPanel";
import Page from "../components/Page";
import { effectiveElectricityTariff, formatEnergy, formatEnergyCost, formatPower } from "../energy";
import { useEnergyForecastQuery } from "../queries/useEnergyForecastQuery";
import { useEnergyQuery } from "../queries/useEnergyQuery";
import { useEnergyTariffSettingsQuery } from "../queries/useEnergyTariffSettingsQuery";
import { useEnergyTariffQuery } from "../queries/useEnergyTariffQuery";
import { useEnergyTariffProvidersQuery } from "../queries/useEnergyTariffProvidersQuery";
import { useEnergyMeterTopologyQuery } from "../queries/useEnergyMeterTopologyQuery";
import type { EnergyTariff } from "../types";

export default function EnergyPage() {
  const energy = useEnergyQuery();
  const forecast = useEnergyForecastQuery();
  const tariff = useEnergyTariffSettingsQuery();
  const liveTariff = useEnergyTariffQuery();
  const tariffProviders = useEnergyTariffProvidersQuery();
  const meterTopology = useEnergyMeterTopologyQuery();
  const [selectedPanel, setSelectedPanel] = useState<EnergyPanel>("home");
  if (energy.isPending) {
    return <div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s]" aria-label="Loading energy"><span /><span /><span /></div>;
  }
  if (energy.isError) {
    return (
      <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] energy-empty">
        <Zap />
        <h2>Energy data is unavailable</h2>
        <p>Haven will reconnect to your meters automatically.</p>
        <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600]" onClick={() => void energy.refetch()}>Try again</button>
      </div>
    );
  }
  const overview = energy.data;
  const hasSolarMeter = overview.sources.some((source) => source.role === "solar");
  const hasBatteryMeter = overview.sources.some((source) => source.role === "battery");
  const gridIsExporting = overview.grid_export_w > 0;
  const gridPower = gridIsExporting ? overview.grid_export_w : overview.grid_import_w;
  const effectiveTariff = effectiveElectricityTariff(tariff.data?.unit_rate_pence_per_kwh);
  const fallbackTariff: EnergyTariff = {
    provider_id: effectiveTariff.isPriceCapFallback ? "price_cap" : "manual",
    provider_name: effectiveTariff.isPriceCapFallback ? "UK electricity price cap" : "Manual tariff",
    kind: effectiveTariff.isPriceCapFallback ? "price_cap" : "manual",
    currency: "GBP",
    unit_rate_minor_per_kwh: effectiveTariff.unitRatePencePerKwh,
    standing_charge_minor_per_day: effectiveTariff.standingChargePencePerDay,
    estimated: effectiveTariff.isPriceCapFallback,
    status: null,
    rates: [],
    updated_at: new Date().toISOString(),
  };
  const snapshotMatchesSettings = liveTariff.data != null && (
    (tariff.data?.scheduled_rates.length ?? 0) > 0
      ? liveTariff.data.provider_id === "scheduled"
      : tariff.data?.unit_rate_pence_per_kwh != null
      ? liveTariff.data.kind === "manual"
        && liveTariff.data.unit_rate_minor_per_kwh === tariff.data.unit_rate_pence_per_kwh
      : tariff.data?.provider
      ? liveTariff.data.provider_id === tariff.data.provider
      : liveTariff.data.kind === "price_cap"
  );
  const activeTariff = snapshotMatchesSettings ? liveTariff.data : fallbackTariff;
  const batteryDetail = !hasBatteryMeter
    ? "No battery meter configured"
    : overview.battery_charge_percent == null
    ? overview.battery_power_w >= 0 ? "Supplying the home" : "Charging now"
    : `${Math.round(overview.battery_charge_percent)}% charged`;
  const measuredCoverage = overview.home_consumption_w > 0
    ? Math.min(100, overview.measured_consumption_w / overview.home_consumption_w * 100)
    : 100;
  return (
    <Page title="Energy" sub="Live power, detailed sources and a local forecast of what comes next">
      <section className="energy-live-hero [display:grid] [grid-template-columns:minmax(240px,.8fr)_minmax(0,1.2fr)] [align-items:stretch] [margin-bottom:10px] [overflow:hidden] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [color:white] [background:radial-gradient(circle_at_18%_20%,rgb(76_150_255_/_.3),transparent_42%),linear-gradient(125deg,#142239,#10151f_68%)] [box-shadow:var(--panel-shadow)] max-[900px]:[grid-template-columns:minmax(210px,.7fr)_minmax(0,1.3fr)] max-[720px]:[grid-template-columns:minmax(0,1fr)]">
        <div className="energy-live-primary [padding:22px] [&>span]:[display:flex] [&>span]:[align-items:center] [&>span]:[gap:7px] [&>span]:[color:#b9c9df] [&>span]:[font-size:10px] [&>span]:[font-weight:650] [&>span]:[text-transform:uppercase] [&>span]:[letter-spacing:.12em] [&>span_svg]:[width:14px] [&_strong]:[display:block] [&_strong]:[margin-top:7px] [&_strong]:[font-size:clamp(32px,4vw,48px)] [&_strong]:[font-weight:630] [&_strong]:[line-height:1] [&_strong]:[letter-spacing:-.055em] [&_p]:[margin:8px_0_0] [&_p]:[color:#b9c9df] [&_p]:[font-size:10px] max-[720px]:[padding:18px]">
          <span><Activity /> Live demand</span>
          <strong>{formatPower(overview.home_consumption_w)}</strong>
          <p>{formatPower(overview.measured_consumption_w)} measured{overview.estimated_consumption_w > 0 && ` · ${formatPower(overview.estimated_consumption_w)} estimated`}</p>
        </div>
        <div className="energy-live-metrics [display:grid] [grid-template-columns:repeat(4,minmax(0,1fr))] [align-items:center] [border-left:1px_solid_rgb(255_255_255_/_.1)] [background:rgb(255_255_255_/_.035)] [&>div]:[min-width:0] [&>div]:[padding:18px] [&>div]:[border-left:1px_solid_rgb(255_255_255_/_.08)] [&>div:first-child]:[border-left:0] [&_small]:[display:block] [&_small]:[overflow:hidden] [&_small]:[color:#9fb1c9] [&_small]:[font-size:9px] [&_small]:[text-overflow:ellipsis] [&_small]:[white-space:nowrap] [&_b]:[display:block] [&_b]:[margin-top:5px] [&_b]:[font-size:16px] max-[720px]:[grid-template-columns:repeat(2,minmax(0,1fr))] max-[720px]:[border-top:1px_solid_rgb(255_255_255_/_.1)] max-[720px]:[border-left:0] max-[720px]:[&>div]:[padding:13px] max-[720px]:[&>div:nth-child(odd)]:[border-left:0] max-[720px]:[&>div:nth-child(n+3)]:[border-top:1px_solid_rgb(255_255_255_/_.08)]">
          <div><small>Recorded today</small><b>{overview.energy_today_kwh == null ? "—" : formatEnergy(overview.energy_today_kwh)}</b></div>
          <div><small>Recorded cost</small><b>{overview.energy_today_kwh == null ? "—" : formatEnergyCost(overview.energy_today_kwh, activeTariff.unit_rate_minor_per_kwh, activeTariff.standing_charge_minor_per_day, activeTariff.currency)}</b></div>
          <div><small>Meter coverage</small><b>{measuredCoverage.toFixed(0)}%</b></div>
          <div><small>Self supplied</small><b>{hasSolarMeter || hasBatteryMeter ? `${overview.self_sufficiency_percent?.toFixed(0) ?? "—"}%` : "—"}</b></div>
        </div>
      </section>
      <div className="energy-source-grid [display:grid] [grid-template-columns:repeat(4,minmax(0,1fr))] [gap:10px] [margin-bottom:10px] max-[900px]:[grid-template-columns:repeat(2,minmax(0,1fr))] max-[720px]:[gap:7px]">
        <EnergySourceCard
          icon={<HousePlug />}
          label="Home use"
          value={formatPower(overview.home_consumption_w)}
          detail={overview.estimated_consumption_w > 0
            ? `${formatPower(overview.measured_consumption_w)} measured · ${formatPower(overview.estimated_consumption_w)} estimated`
            : overview.energy_today_kwh == null ? "No complete energy total yet" : `${formatEnergy(overview.energy_today_kwh)} recorded today`}
          onSelect={() => setSelectedPanel("home")}
          selected={selectedPanel === "home"}
          tone="home"
        />
        <EnergySourceCard
          icon={<Sun />}
          label="Solar"
          value={hasSolarMeter ? formatPower(overview.solar_generation_w) : "—"}
          detail={hasSolarMeter ? "Generating now" : "No solar meter configured"}
          onSelect={() => setSelectedPanel("solar")}
          selected={selectedPanel === "solar"}
          tone="solar"
        />
        <EnergySourceCard
          icon={<BatteryCharging />}
          label="Battery"
          value={hasBatteryMeter ? formatPower(Math.abs(overview.battery_power_w)) : "—"}
          detail={batteryDetail}
          onSelect={() => setSelectedPanel("battery")}
          selected={selectedPanel === "battery"}
          tone="battery"
        />
        <EnergySourceCard
          icon={<UtilityPole />}
          label="Grid"
          value={formatPower(gridPower)}
          detail={overview.grid_power_calculated ? "Calculated from known power" : gridPower < 1 ? "Supply is balanced" : gridIsExporting ? "Exporting surplus" : "Importing now"}
          onSelect={() => setSelectedPanel("grid")}
          selected={selectedPanel === "grid"}
          tone="grid"
        />
      </div>
      <EnergySourceDetails energy={overview} panel={selectedPanel} />
      {meterTopology.data && <EnergyPanelDashboard energy={overview} topology={meterTopology.data} />}
      <div className="energy-section-heading [display:flex] [align-items:baseline] [gap:10px] [margin:22px_2px_8px] [&_span]:[color:var(--text)] [&_span]:[font-size:10px] [&_span]:[font-weight:700] [&_span]:[letter-spacing:.1em] [&_span]:[text-transform:uppercase] [&_p]:[margin:0] [&_p]:[color:var(--text-muted)] [&_p]:[font-size:9px] max-[720px]:[display:block] max-[720px]:[&_p]:[margin-top:3px]">
        <span>Analyse</span>
        <p>Explore demand, cost and where power is going.</p>
      </div>
      <div className="energy-dashboard-grid [display:grid] [grid-template-columns:minmax(0,1.55fr)_minmax(300px,.65fr)] [align-items:start] [gap:10px] [&>.panel]:[margin-bottom:0] max-[900px]:[grid-template-columns:minmax(0,1fr)] mb-4">
        {forecast.data ? (
          <EnergyForecastPanel
            forecast={forecast.data}
            tariff={activeTariff}
          />
        ) : forecast.isError ? (
          <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] flex min-h-32 items-center justify-center text-center">
            <div><Zap className="mx-auto size-5 text-[var(--text-muted)]" /><p className="m-0 mt-2 text-[10px] text-[var(--text-muted)]">The usage forecast is temporarily unavailable.</p></div>
          </section>
        ) : (
          <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] min-h-80 animate-pulse" aria-label="Loading energy forecast" />
        )}
        <EnergyUsagePanel energy={overview} />
      </div>
      {meterTopology.data && (
        <>
          <div className="energy-section-heading [display:flex] [align-items:baseline] [gap:10px] [margin:22px_2px_8px] [&_span]:[color:var(--text)] [&_span]:[font-size:10px] [&_span]:[font-weight:700] [&_span]:[letter-spacing:.1em] [&_span]:[text-transform:uppercase] [&_p]:[margin:0] [&_p]:[color:var(--text-muted)] [&_p]:[font-size:9px] max-[720px]:[display:block] max-[720px]:[&_p]:[margin-top:3px]">
            <span>Health</span>
            <p>Keep an eye on budget, recordings and meter coverage.</p>
          </div>
          <EnergyInsightsPanel forecast={forecast.data} settings={tariff.data} tariff={activeTariff} topology={meterTopology.data} />
          <EnergyMeterSetupPanel topology={meterTopology.data} />
        </>
      )}
      <div className="energy-section-heading [display:flex] [align-items:baseline] [gap:10px] [margin:22px_2px_8px] [&_span]:[color:var(--text)] [&_span]:[font-size:10px] [&_span]:[font-weight:700] [&_span]:[letter-spacing:.1em] [&_span]:[text-transform:uppercase] [&_p]:[margin:0] [&_p]:[color:var(--text-muted)] [&_p]:[font-size:9px] max-[720px]:[display:block] max-[720px]:[&_p]:[margin-top:3px]">
        <span>Configuration</span>
        <p>Review prices and adjust the assumptions behind cost estimates.</p>
      </div>
      <EnergyTariffPanel
        energyTodayKwh={overview.energy_today_kwh}
        forecastNext24hKwh={forecast.data?.home.next_24h_kwh}
        providers={tariffProviders.data ?? []}
        settings={tariff.data}
        tariff={activeTariff}
      />
    </Page>
  );
}
