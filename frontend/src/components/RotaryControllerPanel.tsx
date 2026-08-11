import { MousePointerClick, RotateCcw, RotateCw, Workflow } from "lucide-react";
import type { Capability, Device } from "../types";

interface RotaryChannel {
  number: number;
  dial?: Capability;
  button?: Capability;
}

function channelNumber(capability: Capability) {
  return /^Channel (\d+) (?:dial|button)$/.exec(capability.name)?.[1];
}

function channelEvent(capability?: Capability) {
  if (!capability || typeof capability.value !== "string" || capability.value === "idle") {
    return "Waiting for input";
  }
  const rotation = /^(clockwise|counterclockwise)_(\d+)$/.exec(capability.value);
  if (rotation) {
    const count = Number(rotation[2]);
    return `${count} ${count === 1 ? "tick" : "ticks"} ${rotation[1] === "clockwise" ? "right" : "left"}`;
  }
  return capability.value.replaceAll("_", " ");
}

function channels(device: Device): RotaryChannel[] {
  const grouped = new Map<number, RotaryChannel>();
  device.capabilities
    .filter((capability) => capability.kind === "dimmer_event" || capability.kind === "button_event")
    .forEach((capability) => {
      const parsed = channelNumber(capability);
      if (!parsed) return;
      const number = Number(parsed);
      const channel = grouped.get(number) ?? { number };
      if (capability.kind === "dimmer_event") channel.dial = capability;
      else channel.button = capability;
      grouped.set(number, channel);
    });
  return [...grouped.values()].sort((left, right) => left.number - right.number);
}

export default function RotaryControllerPanel({ device }: { device: Device }) {
  const rotaryChannels = channels(device);
  if (!rotaryChannels.length) return null;
  return (
    <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)]" aria-label="Rotary controller">
      <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><RotateCw className="size-4" /></span>
        <div className="min-w-0 flex-1">
          <h3 className="m-0 text-xs font-semibold">Automation controller</h3>
          <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Three scroll-wheel channels for lights, scenes, and routines</p>
        </div>
        <span className="hidden items-center gap-1.5 text-[9px] text-emerald-500 sm:inline-flex"><Workflow className="size-3" />Ready to automate</span>
      </header>
      <div className="grid gap-px bg-[var(--separator)] sm:grid-cols-3">
        {rotaryChannels.map((channel) => (
          <article className="min-w-0 bg-[var(--surface)] p-4" key={channel.number}>
            <div className="mb-3 flex items-center justify-between gap-2">
              <strong className="text-xs">Channel {channel.number}</strong>
              <span className="rounded-full bg-[var(--surface-muted)] px-2 py-1 text-[8px] font-medium uppercase tracking-wide text-[var(--text-muted)]">Remote channel</span>
            </div>
            <div className="grid grid-cols-[1fr_auto_1fr] items-center gap-2" aria-label={`Channel ${channel.number} controls`}>
              <span className="grid justify-items-center gap-1 text-[8px] text-[var(--text-muted)]"><RotateCcw className="size-4" />Dim down</span>
              <span className="grid justify-items-center gap-1 text-[8px] font-medium text-[var(--text-muted)]">
                <span className="grid size-14 place-items-center rounded-full border border-[var(--separator)] bg-[var(--surface-muted)] shadow-inner"><MousePointerClick className="size-4 text-[var(--accent)]" /></span>
                Press wheel
              </span>
              <span className="grid justify-items-center gap-1 text-[8px] text-[var(--text-muted)]"><RotateCw className="size-4" />Dim up</span>
            </div>
            <dl className="mt-3 grid gap-1.5 text-[9px]">
              <div className="flex min-w-0 items-center justify-between gap-2"><dt className="text-[var(--text-muted)]">Wheel turn</dt><dd className="m-0 truncate capitalize">{channelEvent(channel.dial)}</dd></div>
              <div className="flex min-w-0 items-center justify-between gap-2"><dt className="text-[var(--text-muted)]">Wheel press</dt><dd className="m-0 truncate capitalize">{channelEvent(channel.button)}</dd></div>
            </dl>
          </article>
        ))}
      </div>
      <p className="m-0 flex items-start gap-2 border-t border-[var(--separator)] bg-[var(--surface-muted)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]"><Workflow className="mt-0.5 size-3 shrink-0 text-[var(--accent)]" /><span>Turn or press the scroll wheel to emit automation events. The lower button only selects the active channel on the remote, so it does not appear as an event in Haven.</span></p>
    </section>
  );
}
