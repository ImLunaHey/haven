import { CircuitBoard, PlugZap } from "lucide-react";
import type { ReactNode } from "react";
import { formatPower } from "../energy";
import type { EnergyMeterTopology, EnergyOverview } from "../types";

export default function EnergyPanelDashboard({ topology, energy }: { topology: EnergyMeterTopology; energy: EnergyOverview }) {
  const setupById = new Map(topology.setups.map((setup) => [setup.device_id, setup]));
  const meterById = new Map(topology.meters.map((meter) => [meter.device_id, meter]));
  const breakdownById = new Map(energy.devices.map((device) => [device.id, device]));
  const children = new Map<string, string[]>();
  for (const link of topology.links) children.set(link.parent_device_id, [...(children.get(link.parent_device_id) ?? []), link.child_device_id]);
  const configured = new Set(topology.setups.map((setup) => setup.device_id));
  const roots = topology.setups.filter((setup) => !topology.links.some((link) => link.child_device_id === setup.device_id));
  if (configured.size === 0) return null;

  const renderNode = (deviceId: string, depth = 0): ReactNode => {
    const setup = setupById.get(deviceId);
    const meter = meterById.get(deviceId);
    if (!setup || !meter) return null;
    const breakdown = breakdownById.get(deviceId);
    return (
      <div className="grid gap-2" key={deviceId}>
        <div className="flex items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 py-2.5" style={{ marginLeft: Math.min(depth, 3) * 18 }}>
          <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">{setup.placement === "appliance" ? <PlugZap className="size-3.5" /> : <CircuitBoard className="size-3.5" />}</span>
          <span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{setup.label || meter.name}</b><small className="block text-[8px] uppercase tracking-wide text-[var(--text-muted)]">{setup.placement.replace("_", " ")} · {meter.room_name}</small></span>
          <span className="text-right"><b className="block text-[11px]">{formatPower(meter.power_w)}</b>{breakdown && breakdown.downstream_unmetered_w > 0 && <small className="block text-[8px] text-[var(--warning)]">{formatPower(breakdown.downstream_unmetered_w)} unexplained</small>}</span>
        </div>
        {(children.get(deviceId) ?? []).map((child) => renderNode(child, depth + 1))}
      </div>
    );
  };

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] mb-2.5 overflow-hidden p-0" aria-label="Panels and circuits">
      <div className="flex items-start gap-3 border-b border-[var(--separator)] px-4 py-3.5"><span className="grid size-9 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><CircuitBoard className="size-4" /></span><div><h2 className="m-0 text-sm font-semibold">Panels, circuits &amp; devices</h2><p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Nested live totals without double-counting upstream meters.</p></div></div>
      <div className="grid gap-2 bg-[var(--surface-muted)]/25 p-4">{roots.map((root) => renderNode(root.device_id))}</div>
    </section>
  );
}
