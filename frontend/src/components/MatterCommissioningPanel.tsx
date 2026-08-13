import { Cpu } from "lucide-react";
import { useCommissionMatterDevice } from "../queries/useCommissionMatterDevice";
import { useMatterCommissioningQuery } from "../queries/useMatterCommissioningQuery";
import { useMatterDiscoveryQuery } from "../queries/useMatterDiscoveryQuery";
import MatterCommissioningForm from "./MatterCommissioningForm";
import MatterFabricNodeList from "./MatterFabricNodeList";

export default function MatterCommissioningPanel() {
  const status = useMatterCommissioningQuery();
  const ready = status.data?.state === "ready";
  const discovery = useMatterDiscoveryQuery(ready);
  const commission = useCommissionMatterDevice();

  if (status.isPending) {
    return <p className="m-0 py-4 text-[10px] text-[var(--text-muted)]">Checking Matter fabric…</p>;
  }
  if (status.isError) {
    return <p className="m-0 py-4 text-[10px] text-[var(--text-muted)]">Matter status is temporarily unavailable.</p>;
  }

  const data = status.data;
  return (
    <div className="mt-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3.5">
      <div className="flex items-start gap-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface)] shadow-sm">
          <Cpu className="size-4 text-[var(--accent)]" />
        </span>
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <b className="text-xs">Add a Matter device</b>
            <span className="rounded-full bg-[var(--surface)] px-2 py-1 text-[8px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">
              {data.state === "ready" && !data.recording_healthy ? "recording degraded" : data.state}
            </span>
          </div>
          <p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{data.detail}</p>
        </div>
      </div>

      {ready && (
        <MatterCommissioningForm
          candidates={discovery.data ?? []}
          commissioningError={commission.error?.message}
          discoveryError={discovery.isError}
          isCommissioning={commission.isPending}
          isDiscovering={discovery.isPending || discovery.isFetching}
          onCommission={(input) => commission.mutate(input)}
          status={data}
        />
      )}
      <MatterFabricNodeList nodes={data.commissioned_nodes} />
    </div>
  );
}
