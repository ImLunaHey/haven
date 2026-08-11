import { Cpu, PanelTop } from "lucide-react";
import { isButtonConfiguration } from "../capabilityValues";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { ButtonConfiguration, Capability, Device } from "../types";
import ButtonConfigurationValueEditor from "./ButtonConfigurationValueEditor";

export default function ButtonConfigurationPanel({
  device,
  onConfiguration,
}: {
  device: Device;
  onConfiguration?: (capability: Capability, configuration: ButtonConfiguration) => void;
}) {
  const command = useDeviceCommand();
  const capability = device.capabilities.find((candidate) => candidate.kind === "button_configuration");
  if (!capability || !isButtonConfiguration(capability.value)) return null;
  const send = (configuration: ButtonConfiguration) => {
    if (onConfiguration) onConfiguration(capability, configuration);
    else command.mutate({ deviceId: device.id, capabilityId: capability.id, value: configuration });
  };
  return (
    <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]" aria-label="Button feedback">
      <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-fuchsia-500/10 text-fuchsia-500"><PanelTop className="size-5" /></span>
        <div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">Physical button feedback</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Haptics and backlights stored on the device</p></div>
        <span className="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-[var(--surface)] px-2.5 py-1 text-[9px] text-[var(--text-muted)]"><Cpu className="size-3 text-emerald-500" />Local</span>
      </header>
      <div className="p-4"><ButtonConfigurationValueEditor configuration={capability.value} disabled={!device.available || command.isPending} onChange={send} /></div>
      <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]">Changes are acknowledged by the hardware and return through Haven’s normal event, persistence, automation, and realtime pipeline.</p>
    </section>
  );
}
