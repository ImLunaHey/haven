import { Fan, Lightbulb, Sparkles, Zap } from "lucide-react";
import type { Device } from "../types";
import { formatCapabilityValue } from "../devicePresentation";
import DeviceCapabilityControl from "./DeviceCapabilityControl";
import { isLightingPanelCapability } from "./lightingDevicePanelCapabilities";

export default function LightingDevicePanel({ device }: { device: Device }) {
  const controls = device.capabilities.filter((capability) => capability.writable && isLightingPanelCapability(capability));
  const power = device.capabilities.find((capability) => capability.kind === "power");
  const fan = device.capabilities.some((capability) => capability.kind === "fan");
  const active = device.capabilities.find((capability) => capability.kind === "switch" || capability.kind === "fan")?.value === true;

  return (
    <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]">
      <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className={`grid size-10 shrink-0 place-items-center rounded-xl ${active ? "bg-amber-500/12 text-amber-500" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}>
          {fan ? <Fan className={`size-5 ${active ? "animate-[spin_4s_linear_infinite]" : ""}`} /> : <Lightbulb className="size-5" />}
        </span>
        <div className="min-w-0 flex-1">
          <h3 className="m-0 text-xs font-semibold">{fan ? "Light and airflow" : "Lighting"}</h3>
          <p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Live local state · automation-ready controls</p>
        </div>
        {power && <span className="inline-flex items-center gap-1.5 rounded-full bg-[var(--surface)] px-2.5 py-1 text-[9px] font-semibold text-[var(--text-muted)]"><Zap className="size-3 text-amber-500" />{formatCapabilityValue(power)}</span>}
      </header>
      <div className="grid grid-cols-2 gap-px bg-[var(--separator)] max-sm:grid-cols-1">
        {controls.map((capability) => (
          <div className="flex min-w-0 items-center gap-3 bg-[var(--surface)] p-4" key={capability.id}>
            <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Sparkles className="size-3.5" /></span>
            <div className="min-w-0 flex-1"><b className="block truncate text-[11px]">{capability.name}</b><small className="block truncate text-[9px] text-[var(--text-muted)]">{formatCapabilityValue(capability)}</small></div>
            <DeviceCapabilityControl capability={capability} device={device} />
          </div>
        ))}
      </div>
    </section>
  );
}
