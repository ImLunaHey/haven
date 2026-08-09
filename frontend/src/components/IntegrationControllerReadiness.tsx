import { Bluetooth, Cpu, Radio } from "lucide-react";
import { useIntegrationControllersQuery } from "../queries/useIntegrationControllersQuery";

const icons = { zigbee: Radio, matter: Cpu, bluetooth: Bluetooth };

export default function IntegrationControllerReadiness() {
  const controllers = useIntegrationControllersQuery();
  if (controllers.isPending) return <p className="m-0 py-4 text-[10px] text-[var(--text-muted)]">Checking local controllers…</p>;
  if (controllers.isError) return <p className="m-0 py-4 text-[10px] text-[var(--text-muted)]">Controller readiness is temporarily unavailable.</p>;
  return (
    <div className="mt-3 overflow-hidden rounded-lg border border-[var(--separator)]">
      {controllers.data.filter((controller) => controller.id !== "zigbee").map((controller) => {
        const Icon = icons[controller.id as keyof typeof icons] ?? Cpu;
        const ready = controller.status === "connected" || controller.status === "ready";
        return <div className="flex gap-3 border-b border-[var(--separator)] p-3 last:border-b-0" key={controller.id}><span className="grid size-8 shrink-0 place-items-center rounded-md bg-[var(--surface-muted)]"><Icon className="size-3.5 text-[var(--text-muted)]" /></span><div className="min-w-0 flex-1"><div className="flex items-center justify-between gap-3"><b className="text-[11px]">{controller.name}</b><span className={`rounded-full px-2 py-0.5 text-[8px] font-medium ${ready ? "bg-[color-mix(in_srgb,var(--success)_12%,transparent)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>{controller.status.replaceAll("_", " ")}</span></div><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{controller.detail}</p></div></div>;
      })}
    </div>
  );
}
