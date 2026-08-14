import { useManager } from "@lucid-softworks/dialog-manager";
import { Cpu, Plus } from "lucide-react";
import { openHavenDialog } from "../dialogs";
import { useMatterCommissioningQuery } from "../queries/useMatterCommissioningQuery";
import MatterCommissioningDialog from "./MatterCommissioningDialog";

export default function MatterCommissioningPanel() {
  const dialogs = useManager();
  const status = useMatterCommissioningQuery();
  const data = status.data;
  const openCommissioning = () => {
    openHavenDialog(dialogs, {
      id: "matter-commissioning",
      ariaLabel: "Add a Matter device",
      size: "lg",
      render: (close) => <MatterCommissioningDialog onClose={close} />,
    });
  };

  return (
    <button aria-label="Add a Matter device" className="mt-4 flex w-full items-center gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3.5 text-left text-[var(--text)] transition-colors hover:border-[color-mix(in_srgb,var(--accent)_55%,var(--separator))]" onClick={openCommissioning} type="button">
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)] shadow-sm"><Cpu className="size-4" /></span>
      <span className="min-w-0 flex-1">
        <span className="flex flex-wrap items-center gap-2"><b className="text-xs">Add a Matter device</b>{data && <span className="rounded-full bg-[var(--surface)] px-2 py-1 text-[8px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">{data.state === "ready" && !data.recording_healthy ? "recording degraded" : data.state}</span>}</span>
        <small className="mt-1 block text-[9px] leading-relaxed text-[var(--text-muted)]">{status.isPending ? "Checking Matter fabric…" : status.isError ? "Matter status is temporarily unavailable." : `${data?.commissioned_nodes.length ?? 0} connected · Open pairing and fabric details`}</small>
      </span>
      <span className="grid size-8 shrink-0 place-items-center rounded-md bg-[var(--surface)] text-[var(--accent)]"><Plus className="size-3.5" /></span>
    </button>
  );
}
