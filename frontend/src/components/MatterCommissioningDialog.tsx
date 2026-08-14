import { Cpu, X } from "lucide-react";
import { useCommissionMatterDevice } from "../queries/useCommissionMatterDevice";
import { useMatterCommissioningQuery } from "../queries/useMatterCommissioningQuery";
import { useMatterDiscoveryQuery } from "../queries/useMatterDiscoveryQuery";
import MatterCommissioningForm from "./MatterCommissioningForm";
import MatterFabricNodeList from "./MatterFabricNodeList";

export default function MatterCommissioningDialog({ onClose }: { onClose: () => void }) {
  const status = useMatterCommissioningQuery();
  const ready = status.data?.state === "ready";
  const discovery = useMatterDiscoveryQuery(ready);
  const commission = useCommissionMatterDevice();

  return (
    <section aria-labelledby="matter-commissioning-title">
      <header className="sticky top-0 z-3 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Cpu className="size-4" /></span>
        <div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="matter-commissioning-title">Add a Matter device</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Join Haven as a local controller while keeping existing fabrics connected.</p></div>
        <button aria-label="Close" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
      </header>
      <div className="p-4">
        {status.isPending && <p className="m-0 py-4 text-[10px] text-[var(--text-muted)]">Checking Matter fabric…</p>}
        {status.isError && <p className="m-0 py-4 text-[10px] text-[var(--text-muted)]">Matter status is temporarily unavailable.</p>}
        {status.data && <>
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg bg-[var(--surface-muted)] p-3">
            <p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">{status.data.detail}</p>
            <span className="rounded-full bg-[var(--surface)] px-2 py-1 text-[8px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">{ready && !status.data.recording_healthy ? "recording degraded" : status.data.state}</span>
          </div>
          {ready && <MatterCommissioningForm candidates={discovery.data ?? []} commissioningError={commission.error?.message} discoveryError={discovery.isError} isCommissioning={commission.isPending} isDiscovering={discovery.isPending || discovery.isFetching} onCommission={(input) => commission.mutate(input)} status={status.data} />}
          <MatterFabricNodeList nodes={status.data.commissioned_nodes} />
        </>}
      </div>
    </section>
  );
}
