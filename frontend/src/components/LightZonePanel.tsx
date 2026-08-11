import { Layers3, RadioTower } from "lucide-react";
import { isLightColors } from "../capabilityValues";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device, LightColor } from "../types";
import LightZoneValueEditor from "./LightZoneValueEditor";

export default function LightZonePanel({ device, onColors }: { device: Device; onColors?: (capability: Capability, colors: LightColor[]) => void }) {
  const command = useDeviceCommand();
  const capability = device.capabilities.find((candidate) => candidate.kind === "light_zones");
  if (!capability || !isLightColors(capability.value)) return null;
  const send = (colors: LightColor[]) => {
    if (onColors) onColors(capability, colors);
    else command.mutate({ deviceId: device.id, capabilityId: capability.id, value: colors });
  };
  return <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]" aria-label="Zoned lighting">
    <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-xl bg-violet-500/10 text-violet-500"><Layers3 className="size-5" /></span><div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">Zoned lighting</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">{capability.value.length} individually addressable zones</p></div><span className="inline-flex items-center gap-1.5 rounded-full bg-[var(--surface)] px-2.5 py-1 text-[9px] text-[var(--text-muted)]"><RadioTower className="size-3 text-emerald-500" />Local</span></header>
    <div className="p-4"><LightZoneValueEditor colors={capability.value} disabled={!device.available || command.isPending} onChange={send} /></div>
    <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Presets and individual colours are sent as typed zone data, applied together on the light, and remain available to scenes and automations.</p>
  </section>;
}
