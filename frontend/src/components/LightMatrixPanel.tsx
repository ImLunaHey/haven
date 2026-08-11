import { Grid3X3, RadioTower } from "lucide-react";
import { isLightMatrix } from "../capabilityValues";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device, LightMatrix } from "../types";
import LightMatrixValueEditor from "./LightMatrixValueEditor";

export default function LightMatrixPanel({ device, onMatrix }: { device: Device; onMatrix?: (capability: Capability, matrix: LightMatrix) => void }) {
  const command = useDeviceCommand();
  const capability = device.capabilities.find((candidate) => candidate.kind === "light_matrix");
  if (!capability || !isLightMatrix(capability.value)) return null;
  const pixels = capability.value.tiles.reduce((total, tile) => total + tile.colors.length, 0);
  const send = (matrix: LightMatrix) => {
    if (onMatrix) onMatrix(capability, matrix);
    else command.mutate({ deviceId: device.id, capabilityId: capability.id, value: matrix });
  };
  return <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]" aria-label="Matrix lighting">
    <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-xl bg-fuchsia-500/10 text-fuchsia-500"><Grid3X3 className="size-5" /></span><div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">Matrix lighting</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">{capability.value.tiles.length} {capability.value.tiles.length === 1 ? "panel" : "panels"} · {pixels} individually controlled pixels</p></div><span className="inline-flex items-center gap-1.5 rounded-full bg-[var(--surface)] px-2.5 py-1 text-[9px] text-[var(--text-muted)]"><RadioTower className="size-3 text-emerald-500" />Local</span></header>
    <div className="p-4"><LightMatrixValueEditor matrix={capability.value} disabled={!device.available || command.isPending} onChange={send} /></div>
    <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Panel geometry and pixel colours are read from the device chain. Changes use native matrix packets and flow through scenes, automations, history, and realtime updates.</p>
  </section>;
}
