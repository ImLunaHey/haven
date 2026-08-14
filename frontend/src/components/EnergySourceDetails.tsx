import { BatteryCharging, Gauge, HousePlug, Sun, UtilityPole } from "lucide-react";
import type { EnergyOverview, EnergyRole } from "../types";
import { formatEnergy, formatPower } from "../energy";

export type EnergyPanel = "home" | "solar" | "battery" | "grid";

const panelCopy: Record<EnergyPanel, { title: string; description: string }> = {
  home: { title: "Home demand", description: "Every measured and estimated load contributing right now." },
  solar: { title: "Solar generation", description: "Production from each panel, inverter, or generation meter." },
  battery: { title: "Battery storage", description: "Charge level and live power across storage devices." },
  grid: { title: "Grid connection", description: "Import, export, and the meters reporting your connection." },
};

export default function EnergySourceDetails({ panel, energy }: { panel: EnergyPanel; energy: EnergyOverview }) {
  const sourceRole: EnergyRole | undefined = panel === "home" ? undefined : panel;
  const sources = sourceRole == null ? [] : energy.sources.filter((source) => source.role === sourceRole);
  const rows = panel === "home"
    ? energy.devices.map((device) => ({
        id: device.id,
        name: device.name,
        power: device.power_w,
        detail: device.estimated_power_w > 0 ? `${formatPower(device.estimated_power_w)} estimated` : "Metered live",
        available: true,
      }))
    : sources.map((source) => ({
        id: `${source.device_id}:${source.capability_id}`,
        name: source.name,
        power: source.power_w,
        detail: source.energy_today_kwh == null ? (source.available ? "Reporting live" : "Unavailable") : `${formatEnergy(source.energy_today_kwh)} today`,
        available: source.available,
      }));
  const copy = panelCopy[panel];

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] mb-2.5 grid min-w-0 grid-cols-[minmax(230px,.72fr)_minmax(0,1.28fr)] gap-5 p-4 max-[780px]:grid-cols-1" aria-label={`${copy.title} details`}>
      <div className="min-w-0">
        <div className="flex items-start gap-3">
          <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">
            {panel === "home" ? <HousePlug className="size-4" /> : panel === "solar" ? <Sun className="size-4" /> : panel === "battery" ? <BatteryCharging className="size-4" /> : <UtilityPole className="size-4" />}
          </span>
          <div>
            <p className="m-0 text-[9px] font-semibold uppercase tracking-[.12em] text-[var(--text-muted)]">Panel details</p>
            <h2 className="m-0 mt-0.5 text-sm font-semibold">{copy.title}</h2>
            <p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">{copy.description}</p>
          </div>
        </div>
        <div className="mt-4 grid grid-cols-2 gap-2">
          {panelStats(panel, energy).map((stat) => (
            <div className="rounded-lg bg-[var(--surface-muted)] p-3" key={stat.label}>
              <small className="block text-[9px] text-[var(--text-muted)]">{stat.label}</small>
              <b className="mt-1 block text-sm">{stat.value}</b>
            </div>
          ))}
        </div>
      </div>

      <div className="min-w-0 border-l border-[var(--separator)] pl-5 max-[780px]:border-l-0 max-[780px]:border-t max-[780px]:pl-0 max-[780px]:pt-4">
        <div className="mb-2 flex items-center justify-between gap-3">
          <h3 className="m-0 text-[11px] font-semibold">{panel === "home" ? "Live contributors" : "Connected sources"}</h3>
          <span className="text-[9px] text-[var(--text-muted)]">{rows.length} {rows.length === 1 ? "source" : "sources"}</span>
        </div>
        {rows.length === 0 ? (
          <div className="grid min-h-28 place-items-center rounded-lg border border-dashed border-[var(--separator)] bg-[var(--surface-muted)]/45 p-4 text-center">
            <div>
              <Gauge className="mx-auto size-5 text-[var(--text-muted)]" />
              <p className="m-0 mt-2 text-[10px] text-[var(--text-muted)]">
                {panel === "grid" && energy.grid_power_calculated
                  ? "No grid meter is reporting, so Haven is calculating the balance from home, solar, and battery power."
                  : `No ${panel === "solar" ? "solar meters or panels" : `${panel} sources`} are reporting yet.`}
              </p>
            </div>
          </div>
        ) : (
          <div className="grid max-h-52 gap-1 overflow-y-auto pr-1">
            {rows.map((row) => (
              <div className="flex items-center gap-3 rounded-lg px-2.5 py-2 hover:bg-[var(--surface-muted)]" key={row.id}>
                <span className={`size-1.5 shrink-0 rounded-full ${row.available ? "bg-[var(--success)]" : "bg-[var(--text-muted)]"}`} />
                <div className="min-w-0 flex-1">
                  <b className="block truncate text-[10px]">{row.name}</b>
                  <small className="block truncate text-[9px] text-[var(--text-muted)]">{row.detail}</small>
                </div>
                <strong className="shrink-0 text-[11px]">{formatPower(Math.abs(row.power))}</strong>
              </div>
            ))}
          </div>
        )}
      </div>
    </section>
  );
}

function panelStats(panel: EnergyPanel, energy: EnergyOverview) {
  const hasSolarMeter = energy.sources.some((source) => source.role === "solar");
  const hasBatteryMeter = energy.sources.some((source) => source.role === "battery");
  if (panel === "home") {
    return [
      { label: "Demand now", value: formatPower(energy.home_consumption_w) },
      { label: "Recorded today", value: energy.energy_today_kwh == null ? "—" : formatEnergy(energy.energy_today_kwh) },
      { label: "Measured", value: formatPower(energy.measured_consumption_w) },
      { label: "Estimated", value: formatPower(energy.estimated_consumption_w) },
    ];
  }
  if (panel === "solar") {
    return [
      { label: "Generating", value: hasSolarMeter ? formatPower(energy.solar_generation_w) : "—" },
      { label: "Exporting", value: formatPower(energy.grid_export_w) },
      { label: "Online", value: String(energy.sources.filter((source) => source.role === "solar" && source.available).length) },
      { label: "Self supplied", value: hasSolarMeter || hasBatteryMeter ? `${energy.self_sufficiency_percent?.toFixed(0) ?? "—"}%` : "—" },
    ];
  }
  if (panel === "battery") {
    return [
      { label: energy.battery_power_w < 0 ? "Charging" : "Discharging", value: hasBatteryMeter ? formatPower(Math.abs(energy.battery_power_w)) : "—" },
      { label: "Charge", value: energy.battery_charge_percent == null ? "—" : `${Math.round(energy.battery_charge_percent)}%` },
      { label: "Devices", value: String(energy.sources.filter((source) => source.role === "battery").length) },
      { label: "State", value: !hasBatteryMeter ? "Not metered" : Math.abs(energy.battery_power_w) < 1 ? "Idle" : energy.battery_power_w < 0 ? "Storing" : "Supplying" },
    ];
  }
  return [
    { label: energy.grid_export_w > 0 ? "Exporting" : "Importing", value: formatPower(Math.max(energy.grid_export_w, energy.grid_import_w)) },
    { label: "Source", value: energy.grid_power_calculated ? "Calculated" : "Grid meter" },
    { label: "Home demand", value: formatPower(energy.home_consumption_w) },
    { label: "Balance", value: energy.grid_export_w > 0 ? "Surplus" : energy.grid_import_w > 0 ? "Drawing" : "Balanced" },
  ];
}
