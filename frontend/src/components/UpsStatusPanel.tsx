import { Activity, BatteryCharging, BellRing, Clock3, Gauge, Power, ShieldAlert, Zap } from "lucide-react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Device } from "../types";
import { disruptiveUpsCommand, formatUpsRuntime, upsCapability, upsCommandLabel, upsNumber, upsNumberNamed } from "./upsPanel";

export default function UpsStatusPanel({ device, onOperation }: { device: Device; onOperation?: (operation: string) => void }) {
  const command = useDeviceCommand();
  const operations = upsCapability(device, "ups_command");
  const battery = upsNumber(device, "battery");
  const runtime = upsNumber(device, "duration");
  const load = upsNumber(device, "load_percentage");
  const power = upsNumber(device, "power");
  const lineVoltage = upsNumberNamed(device, "Input Voltage");
  const onLine = upsCapability(device, "power_detected")?.value === true;
  const problem = upsCapability(device, "problem")?.value === true;
  const status = upsCapability(device, "enumeration")?.value;
  const options = operations?.options ?? [];

  const run = (operation: string) => {
    if (!operations) return;
    if (disruptiveUpsCommand(operation) && !window.confirm(`${upsCommandLabel(operation)} on ${device.name}? This can interrupt connected equipment.`)) return;
    if (onOperation) onOperation(operation);
    else command.mutate({ deviceId: device.id, capabilityId: operations.id, value: operation });
  };

  return <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)]" aria-label="UPS operations">
    <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className={`grid size-10 shrink-0 place-items-center rounded-lg ${problem ? "bg-red-500/10 text-red-500" : onLine ? "bg-emerald-500/10 text-emerald-500" : "bg-amber-500/10 text-amber-500"}`}><BatteryCharging className="size-5" /></span><div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">{problem ? "UPS needs attention" : onLine ? "Protected and online" : "Running on battery"}</h3><p className="m-0 mt-1 truncate text-[9px] capitalize text-[var(--text-muted)]">{typeof status === "string" ? status : "Live power protection telemetry"}</p></div><span className="text-right"><strong className="block text-lg leading-none">{battery == null ? "—" : `${Math.round(battery)}%`}</strong><small className="text-[8px] text-[var(--text-muted)]">Battery</small></span></header>
    <dl className="grid grid-cols-4 gap-px bg-[var(--separator)] max-sm:grid-cols-2"><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Clock3 className="size-3" />Runtime</dt><dd className="mt-1 text-sm font-semibold">{formatUpsRuntime(runtime)}</dd></div><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Gauge className="size-3" />Load</dt><dd className="mt-1 text-sm font-semibold">{load == null ? "Unknown" : `${Math.round(load)}%`}</dd></div><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Zap className="size-3" />Draw</dt><dd className="mt-1 text-sm font-semibold">{power == null ? "Unknown" : `${Math.round(power)} W`}</dd></div><div className="bg-[var(--surface)] p-4"><dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Activity className="size-3" />Input</dt><dd className="mt-1 text-sm font-semibold">{lineVoltage == null ? onLine ? "Online" : "Battery" : `${lineVoltage.toFixed(1)} V`}</dd></div></dl>
    {options.length > 0 && <div className="border-t border-[var(--separator)] p-4"><div className="mb-3 flex items-center justify-between gap-3"><div><h4 className="m-0 text-[10px] font-semibold">Hardware operations</h4><p className="m-0 mt-0.5 text-[8px] text-[var(--text-muted)]">Only commands advertised by this UPS are available</p></div><BellRing className="size-4 text-[var(--text-muted)]" /></div><div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1">{options.map((operation) => { const disruptive = disruptiveUpsCommand(operation); const Icon = disruptive ? ShieldAlert : operation.startsWith("load.") || operation.includes(".load.") ? Power : operation.startsWith("test.") ? Activity : BellRing; return <button key={operation} type="button" disabled={command.isPending || !device.available} onClick={() => run(operation)} className={`flex min-h-10 items-center gap-2 rounded-md border px-3 py-2 text-left text-[10px] font-medium transition disabled:opacity-45 ${disruptive ? "border-red-500/20 bg-red-500/5 text-red-600 hover:bg-red-500/10 [[data-theme=dark]_&]:text-red-400" : "border-[var(--separator)] bg-[var(--surface-muted)] hover:bg-[var(--surface)]"}`}><Icon className="size-3.5 shrink-0" />{upsCommandLabel(operation)}</button>; })}</div></div>}
    <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Line loss, battery level, remaining runtime, overloads and test outcomes flow into Haven automations without polling this screen.</p>
  </section>;
}
