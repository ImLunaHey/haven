import { Cpu, Sparkles } from "lucide-react";
import { isLightingEffect } from "../capabilityValues";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device, LightingEffect } from "../types";
import LightingEffectValueEditor from "./LightingEffectValueEditor";

export default function LightingEffectPanel({ device, onEffect }: { device: Device; onEffect?: (capability: Capability, effect: LightingEffect) => void }) {
  const command = useDeviceCommand();
  const capability = device.capabilities.find((candidate) => candidate.kind === "lighting_effect");
  if (!capability || !isLightingEffect(capability.value)) return null;
  const send = (effect: LightingEffect) => {
    if (onEffect) onEffect(capability, effect);
    else command.mutate({ deviceId: device.id, capabilityId: capability.id, value: effect });
  };
  return <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]" aria-label="Firmware effects">
    <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-xl bg-violet-500/10 text-violet-500"><Sparkles className="size-5" /></span><div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">On-device effects</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Runs locally on the light without continuous streaming</p></div><span className="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-[var(--surface)] px-2.5 py-1 text-[9px] text-[var(--text-muted)]"><Cpu className="size-3 text-emerald-500" />Firmware</span></header>
    <div className="p-4"><LightingEffectValueEditor effect={capability.value} options={capability.options} disabled={!device.available || command.isPending} onChange={send} /></div>
    <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Effect mode, cycle speed, direction, duration, and palette are read from and commanded through the device’s native protocol.</p>
  </section>;
}
