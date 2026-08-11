import { BatteryCharging, HousePlug, Leaf, Sun, UtilityPole, Zap } from "lucide-react";
import EnergyBreakdownList from "../components/EnergyBreakdownList";
import EnergyFlowDiagram from "../components/EnergyFlowDiagram";
import EnergySourceCard from "../components/EnergySourceCard";
import Page from "../components/Page";
import { formatEnergy, formatPower } from "../energy";
import { useEnergyQuery } from "../queries/useEnergyQuery";

export default function EnergyPage() {
  const energy = useEnergyQuery();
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
  const estimatedLoads = overview.devices.filter((load) => load.estimated_power_w > 0).length;
  const measuredLoads = overview.devices.filter((load) => load.measured_power_w > 0).length;
  const gridIsExporting = overview.grid_export_w > 0;
  const gridPower = gridIsExporting ? overview.grid_export_w : overview.grid_import_w;
  const batteryDetail = overview.battery_charge_percent == null
    ? overview.battery_power_w >= 0 ? "Supplying the home" : "Charging now"
    : `${Math.round(overview.battery_charge_percent)}% charged`;
  return (
    <Page title="Energy" sub="Generation, storage and every load in one live view">
      <div className="energy-source-grid">
        <EnergySourceCard
          icon={<HousePlug />}
          label="Home use"
          value={formatPower(overview.home_consumption_w)}
          detail={overview.estimated_consumption_w > 0
            ? `${formatPower(overview.measured_consumption_w)} measured · ${formatPower(overview.estimated_consumption_w)} estimated`
            : `${formatEnergy(overview.energy_today_kwh)} today`}
          tone="home"
        />
        <EnergySourceCard
          icon={<Sun />}
          label="Solar"
          value={formatPower(overview.solar_generation_w)}
          detail="Generating now"
          tone="solar"
        />
        <EnergySourceCard
          icon={<BatteryCharging />}
          label="Battery"
          value={formatPower(Math.abs(overview.battery_power_w))}
          detail={batteryDetail}
          tone="battery"
        />
        <EnergySourceCard
          icon={<UtilityPole />}
          label="Grid"
          value={formatPower(gridPower)}
          detail={gridPower < 1 ? "Supply is balanced" : gridIsExporting ? "Exporting surplus" : "Importing now"}
          tone="grid"
        />
      </div>
      <div className="energy-insight-row">
        <div><Leaf /><span><b>{overview.self_sufficiency_percent?.toFixed(0) ?? "—"}%</b><small>Self sufficient now</small></span></div>
        <p>
          Haven is measuring {measuredLoads} {measuredLoads === 1 ? "load" : "loads"}
          {estimatedLoads > 0 && ` and estimating ${estimatedLoads}`} across {overview.rooms.length} rooms.
          {estimatedLoads > 0 && " Estimates follow live device state and configured rated draw; a real meter always takes priority."}
        </p>
      </div>
      <EnergyFlowDiagram energy={overview} />
      <div className="energy-breakdown-grid">
        <EnergyBreakdownList title="Usage by device" items={overview.devices} emptyMessage="No device-level power meters yet." />
        <EnergyBreakdownList title="Usage by room" items={overview.rooms} emptyMessage="Assign power meters to rooms to see this breakdown." />
      </div>
    </Page>
  );
}
