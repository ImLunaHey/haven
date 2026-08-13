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
    return <div className="loading" aria-label="Loading energy"><span /><span /><span /></div>;
  }
  if (energy.isError) {
    return (
      <div className="empty energy-empty">
        <Zap />
        <h2>Energy data is unavailable</h2>
        <p>Haven will reconnect to your meters automatically.</p>
        <button className="primary" onClick={() => void energy.refetch()}>Try again</button>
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
      <section className="energy-live-hero">
        <div className="energy-live-primary">
          <span><Activity /> Live demand</span>
          <strong>{formatPower(overview.home_consumption_w)}</strong>
          <p>{formatPower(overview.measured_consumption_w)} measured{overview.estimated_consumption_w > 0 && ` · ${formatPower(overview.estimated_consumption_w)} estimated`}</p>
        </div>
        <div className="energy-live-metrics">
          <div><small>Recorded today</small><b>{overview.energy_today_kwh == null ? "—" : formatEnergy(overview.energy_today_kwh)}</b></div>
          <div><small>Recorded cost</small><b>{overview.energy_today_kwh == null ? "—" : formatEnergyCost(overview.energy_today_kwh, activeTariff.unit_rate_minor_per_kwh, activeTariff.standing_charge_minor_per_day, activeTariff.currency)}</b></div>
          <div><small>Meter coverage</small><b>{measuredCoverage.toFixed(0)}%</b></div>
          <div><small>Self supplied</small><b>{hasSolarMeter || hasBatteryMeter ? `${overview.self_sufficiency_percent?.toFixed(0) ?? "—"}%` : "—"}</b></div>
        </div>
      </section>
      <div className="energy-source-grid">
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
      <div className="energy-section-heading">
        <span>Analyse</span>
        <p>Explore demand, cost and where power is going.</p>
      </div>
      <div className="energy-dashboard-grid mb-4">
        {forecast.data ? (
          <EnergyForecastPanel
            forecast={forecast.data}
            tariff={activeTariff}
          />
        ) : forecast.isError ? (
          <section className="panel flex min-h-32 items-center justify-center text-center">
            <div><Zap className="mx-auto size-5 text-[var(--text-muted)]" /><p className="m-0 mt-2 text-[10px] text-[var(--text-muted)]">The usage forecast is temporarily unavailable.</p></div>
          </section>
        ) : (
          <section className="panel min-h-80 animate-pulse" aria-label="Loading energy forecast" />
        )}
        <EnergyUsagePanel energy={overview} />
      </div>
      {meterTopology.data && (
        <>
          <div className="energy-section-heading">
            <span>Health</span>
            <p>Keep an eye on budget, recordings and meter coverage.</p>
          </div>
          <EnergyInsightsPanel forecast={forecast.data} settings={tariff.data} tariff={activeTariff} topology={meterTopology.data} />
          <EnergyMeterSetupPanel topology={meterTopology.data} />
        </>
      )}
      <div className="energy-section-heading">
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
