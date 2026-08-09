import { BatteryCharging, HousePlug, MoveDown, MoveRight, Sun, UtilityPole } from "lucide-react";
import type { EnergyOverview } from "../types";
import { formatPower } from "../energy";

export default function EnergyFlowDiagram({ energy }: { energy: EnergyOverview }) {
  const gridValue = energy.grid_export_w > 0
    ? energy.grid_export_w
    : energy.grid_import_w;
  const gridDirection = gridValue < 1
    ? "Balanced"
    : energy.grid_export_w > 0 ? "Exporting" : "Importing";
  const batteryDirection = Math.abs(energy.battery_power_w) < 1
    ? "Idle"
    : energy.battery_power_w >= 0 ? "Powering home" : "Charging";
  return (
    <section className="panel energy-flow" aria-label="Live energy flow">
      <div className="flow-node solar">
        <Sun />
        <span><small>Solar</small><b>{formatPower(energy.solar_generation_w)}</b></span>
      </div>
      <MoveDown className="flow-arrow solar-arrow" aria-hidden="true" />
      <div className="flow-node grid">
        <UtilityPole />
        <span><small>{gridDirection}</small><b>{formatPower(gridValue)}</b></span>
      </div>
      <MoveRight className={`flow-arrow grid-arrow ${energy.grid_export_w > 0 ? "reverse" : ""}`} aria-hidden="true" />
      <div className="flow-node home">
        <HousePlug />
        <span><small>Home</small><b>{formatPower(energy.home_consumption_w)}</b></span>
      </div>
      <MoveRight className={`flow-arrow battery-arrow ${energy.battery_power_w >= 0 ? "reverse" : ""}`} aria-hidden="true" />
      <div className="flow-node battery">
        <BatteryCharging />
        <span>
          <small>{batteryDirection}</small>
          <b>{formatPower(Math.abs(energy.battery_power_w))}</b>
          {energy.battery_charge_percent != null && <em>{Math.round(energy.battery_charge_percent)}%</em>}
        </span>
      </div>
    </section>
  );
}
