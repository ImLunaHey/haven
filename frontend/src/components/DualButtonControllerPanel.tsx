import { MousePointerClick, Workflow } from "lucide-react";
import type { Capability, Device } from "../types";

function buttons(device: Device) {
  if (device.metadata.model?.toLowerCase() !== "bilresa dual button") return [];
  return device.capabilities
    .filter((capability) => capability.kind === "button_event")
    .sort((left, right) => left.name.localeCompare(right.name));
}

function eventLabel(capability: Capability) {
  if (typeof capability.value !== "string" || capability.value === "idle") {
    return "Waiting for input";
  }
  return capability.value.replaceAll("_", " ");
}

export default function DualButtonControllerPanel({ device }: { device: Device }) {
  const controllerButtons = buttons(device);
  if (!controllerButtons.length) return null;

  return (
    <section className="mt-5 overflow-hidden rounded-xl border border-[var(--separator)]" aria-label="Dual-button controller">
      <header className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><MousePointerClick className="size-4" /></span>
        <div className="min-w-0 flex-1">
          <h3 className="m-0 text-xs font-semibold">Automation controller</h3>
          <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Two independent buttons for scenes and routines</p>
        </div>
        <span className="hidden items-center gap-1.5 text-[9px] text-emerald-500 sm:inline-flex"><Workflow className="size-3" />Ready to automate</span>
      </header>

      <div className="grid gap-px bg-[var(--separator)] grid-cols-2">
        {controllerButtons.map((button, index) => (
          <article className="min-w-0 bg-[var(--surface)] p-4 text-center" key={button.id}>
            <div className="mx-auto grid size-16 place-items-center rounded-full border border-[var(--separator)] bg-[var(--surface-muted)] shadow-inner" aria-hidden="true">
              <MousePointerClick className={`size-5 ${index === 0 ? "text-amber-500" : "text-sky-500"}`} />
            </div>
            <strong className="mt-2 block text-xs">{button.name}</strong>
            <span className="mt-1 block truncate text-[10px] font-medium capitalize">{eventLabel(button)}</span>
            <div className="mt-3 flex flex-wrap justify-center gap-1" aria-label={`${button.name} supported gestures`}>
              {["Single", "Double", "Hold", "Release"].map((gesture) => (
                <span className="rounded-full bg-[var(--surface-muted)] px-2 py-1 text-[8px] text-[var(--text-muted)]" key={gesture}>{gesture}</span>
              ))}
            </div>
          </article>
        ))}
      </div>

      <p className="m-0 flex items-start gap-2 border-t border-[var(--separator)] bg-[var(--surface-muted)] px-4 py-3 text-[9px] leading-relaxed text-[var(--text-muted)]"><Workflow className="mt-0.5 size-3 shrink-0 text-[var(--accent)]" /><span>Every button gesture is a live event and can be used directly as a WHEN trigger in Automations.</span></p>
    </section>
  );
}
