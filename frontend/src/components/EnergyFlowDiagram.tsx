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
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] energy-flow [display:grid] [grid-template-areas:'._solar_._._.'_'._solar-arrow_._._.'_'grid_grid-arrow_home_battery-arrow_battery'] [grid-template-columns:minmax(125px,1fr)_34px_minmax(145px,1.15fr)_34px_minmax(125px,1fr)] [align-items:center] [gap:8px] [margin-bottom:10px] [padding:22px] max-[720px]:[grid-template-areas:'solar'_'solar-arrow'_'home'_'grid-arrow'_'grid'_'battery-arrow'_'battery'] max-[720px]:[grid-template-columns:minmax(0,1fr)] max-[720px]:[padding:16px] max-[720px]:[&_.grid-arrow]:[justify-self:center] max-[720px]:[&_.grid-arrow]:[transform:rotate(90deg)] max-[720px]:[&_.battery-arrow]:[justify-self:center] max-[720px]:[&_.battery-arrow]:[transform:rotate(90deg)] max-[720px]:[&_.grid-arrow.reverse]:[transform:rotate(270deg)] max-[720px]:[&_.battery-arrow.reverse]:[transform:rotate(270deg)]" aria-label="Live energy flow">
      <div className="flow-node [display:flex] [min-width:0] [align-items:center] [justify-content:center] [gap:10px] [padding:13px] [border:1px_solid_var(--separator)] [border-radius:14px] [background:var(--surface-muted)] [&.solar]:[grid-area:solar] [&.grid]:[grid-area:grid] [&.home]:[grid-area:home] [&.battery]:[grid-area:battery] [&>svg]:[flex:0_0_20px] [&>svg]:[width:20px] [&>svg]:[color:var(--text-muted)] [&.solar>svg]:[color:#d18300] [&.battery>svg]:[color:#16835f] [&.home>svg]:[color:var(--accent)] [&_span]:[display:flex] [&_span]:[min-width:0] [&_span]:[flex-direction:column] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:9px] [&_small]:[font-style:normal] [&_em]:[color:var(--text-muted)] [&_em]:[font-size:9px] [&_em]:[font-style:normal] [&_b]:[font-size:14px] [&_b]:[white-space:nowrap] solar">
        <Sun />
        <span><small>Solar</small><b>{formatPower(energy.solar_generation_w)}</b></span>
      </div>
      <MoveDown className="flow-arrow [width:16px] [color:var(--text-muted)] [&.reverse]:[transform:rotate(180deg)] solar-arrow [grid-area:solar-arrow] [justify-self:center]" aria-hidden="true" />
      <div className="flow-node [display:flex] [min-width:0] [align-items:center] [justify-content:center] [gap:10px] [padding:13px] [border:1px_solid_var(--separator)] [border-radius:14px] [background:var(--surface-muted)] [&.solar]:[grid-area:solar] [&.grid]:[grid-area:grid] [&.home]:[grid-area:home] [&.battery]:[grid-area:battery] [&>svg]:[flex:0_0_20px] [&>svg]:[width:20px] [&>svg]:[color:var(--text-muted)] [&.solar>svg]:[color:#d18300] [&.battery>svg]:[color:#16835f] [&.home>svg]:[color:var(--accent)] [&_span]:[display:flex] [&_span]:[min-width:0] [&_span]:[flex-direction:column] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:9px] [&_small]:[font-style:normal] [&_em]:[color:var(--text-muted)] [&_em]:[font-size:9px] [&_em]:[font-style:normal] [&_b]:[font-size:14px] [&_b]:[white-space:nowrap] grid">
        <UtilityPole />
        <span><small>{gridDirection}</small><b>{formatPower(gridValue)}</b></span>
      </div>
      <MoveRight className={`flow-arrow [width:16px] [color:var(--text-muted)] [&.reverse]:[transform:rotate(180deg)] grid-arrow [grid-area:grid-arrow] ${energy.grid_export_w > 0 ? "reverse" : ""}`} aria-hidden="true" />
      <div className="flow-node [display:flex] [min-width:0] [align-items:center] [justify-content:center] [gap:10px] [padding:13px] [border:1px_solid_var(--separator)] [border-radius:14px] [background:var(--surface-muted)] [&.solar]:[grid-area:solar] [&.grid]:[grid-area:grid] [&.home]:[grid-area:home] [&.battery]:[grid-area:battery] [&>svg]:[flex:0_0_20px] [&>svg]:[width:20px] [&>svg]:[color:var(--text-muted)] [&.solar>svg]:[color:#d18300] [&.battery>svg]:[color:#16835f] [&.home>svg]:[color:var(--accent)] [&_span]:[display:flex] [&_span]:[min-width:0] [&_span]:[flex-direction:column] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:9px] [&_small]:[font-style:normal] [&_em]:[color:var(--text-muted)] [&_em]:[font-size:9px] [&_em]:[font-style:normal] [&_b]:[font-size:14px] [&_b]:[white-space:nowrap] home [[data-theme=dark]_&_.mode-mark]:[color:var(--text-muted)] [[data-theme=dark]_&_.mode-mark]:[background:var(--surface-muted)] [&_.mode-mark]:[width:40px] [&_.mode-mark]:[height:40px] [&_.mode-mark]:[border-radius:7px] [&_.mode-mark]:[color:var(--text-muted)] [&_.mode-mark]:[background:var(--surface-muted)] max-[720px]:[&_.mode-mark]:[width:36px] max-[720px]:[&_.mode-mark]:[height:36px]">
        <HousePlug />
        <span><small>Home</small><b>{formatPower(energy.home_consumption_w)}</b></span>
      </div>
      <MoveRight className={`flow-arrow [width:16px] [color:var(--text-muted)] [&.reverse]:[transform:rotate(180deg)] battery-arrow [grid-area:battery-arrow] ${energy.battery_power_w >= 0 ? "reverse" : ""}`} aria-hidden="true" />
      <div className="flow-node [display:flex] [min-width:0] [align-items:center] [justify-content:center] [gap:10px] [padding:13px] [border:1px_solid_var(--separator)] [border-radius:14px] [background:var(--surface-muted)] [&.solar]:[grid-area:solar] [&.grid]:[grid-area:grid] [&.home]:[grid-area:home] [&.battery]:[grid-area:battery] [&>svg]:[flex:0_0_20px] [&>svg]:[width:20px] [&>svg]:[color:var(--text-muted)] [&.solar>svg]:[color:#d18300] [&.battery>svg]:[color:#16835f] [&.home>svg]:[color:var(--accent)] [&_span]:[display:flex] [&_span]:[min-width:0] [&_span]:[flex-direction:column] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:9px] [&_small]:[font-style:normal] [&_em]:[color:var(--text-muted)] [&_em]:[font-size:9px] [&_em]:[font-style:normal] [&_b]:[font-size:14px] [&_b]:[white-space:nowrap] battery">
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
