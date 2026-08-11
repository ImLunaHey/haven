import { Cable, Power } from "lucide-react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device } from "../types";

export default function SwitchChannelPanel({
  device,
  onCommand,
}: {
  device: Device;
  onCommand?: (capability: Capability, value: Capability["value"]) => void;
}) {
  const command = useDeviceCommand();
  const channels = device.capabilities.filter((capability) => capability.kind === "switch_channel");
  const send = (capability: Capability) => {
    const value = capability.value !== true;
    if (onCommand) onCommand(capability, value);
    else command.mutate({ deviceId: device.id, capabilityId: capability.id, value });
  };
  if (!channels.length) return null;
  return (
    <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)]" aria-label="Switch channels">
      <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-9 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cable className="size-4" /></span>
        <div><h3 className="m-0 text-xs font-semibold">Switch channels</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Independent local circuits · available to scenes and automations</p></div>
      </header>
      <div className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,9rem),1fr))] gap-px bg-[var(--separator)]">
        {channels.map((channel) => {
          const on = channel.value === true;
          return <button key={channel.id} type="button" role="switch" aria-checked={on} disabled={!device.available || command.isPending} onClick={() => send(channel)} className="flex min-h-20 min-w-0 items-center gap-3 bg-[var(--surface)] p-4 text-left transition hover:bg-[var(--surface-muted)] disabled:opacity-45"><span className={`grid size-9 shrink-0 place-items-center rounded-lg ${on ? "bg-emerald-500/12 text-emerald-500" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}><Power className="size-4" /></span><span className="min-w-0"><b className="block truncate text-xs">{channel.name}</b><small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">{on ? "On" : "Off"}</small></span></button>;
        })}
      </div>
    </section>
  );
}
