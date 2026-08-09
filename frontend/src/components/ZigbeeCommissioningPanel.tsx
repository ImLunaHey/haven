import { CircleAlert, LoaderCircle, RadioTower, ShieldCheck, Square, TriangleAlert } from "lucide-react";
import { useEffect, useState } from "react";
import { useCreateZigbeeNetwork } from "../queries/useCreateZigbeeNetwork";
import { useStartZigbeeCommissioning } from "../queries/useStartZigbeeCommissioning";
import { useStopZigbeeCommissioning } from "../queries/useStopZigbeeCommissioning";
import { useZigbeeCommissioningQuery } from "../queries/useZigbeeCommissioningQuery";
import ZigbeeBackupControls from "./ZigbeeBackupControls";

function secondsRemaining(expiresAt: string | null | undefined) {
  if (!expiresAt) return 0;
  return Math.max(0, Math.ceil((new Date(expiresAt).getTime() - Date.now()) / 1_000));
}

export default function ZigbeeCommissioningPanel() {
  const statusQuery = useZigbeeCommissioningQuery();
  const start = useStartZigbeeCommissioning();
  const stop = useStopZigbeeCommissioning();
  const createNetwork = useCreateZigbeeNetwork();
  const status = statusQuery.data;
  const [remaining, setRemaining] = useState(0);
  const [confirmFormation, setConfirmFormation] = useState(false);

  useEffect(() => {
    setRemaining(secondsRemaining(status?.permit_join_until));
    if (!status?.permit_join_until) return;
    const timer = window.setInterval(
      () => setRemaining(secondsRemaining(status.permit_join_until)),
      1_000,
    );
    return () => window.clearInterval(timer);
  }, [status?.permit_join_until]);

  if (statusQuery.isPending) {
    return (
      <div className="mt-3 flex items-center gap-2 rounded-lg border border-[var(--separator)] p-4 text-[10px] text-[var(--text-muted)]">
        <LoaderCircle className="size-3.5 animate-spin" />
        Checking the Zigbee coordinator…
      </div>
    );
  }
  if (statusQuery.isError || !status) {
    return (
      <div className="mt-3 flex items-center gap-2 rounded-lg border border-[var(--separator)] p-4 text-[10px] text-[var(--text-muted)]">
        <CircleAlert className="size-3.5" />
        Zigbee setup is temporarily unavailable.
      </div>
    );
  }

  const commissioning = status.state === "commissioning";
  const ready = status.state === "ready";
  const failed = status.state === "error";
  const busy = start.isPending || stop.isPending || createNetwork.isPending;
  const mutationError = start.isError || stop.isError || createNetwork.isError;

  return (
    <section className="mt-3 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)]" aria-label="Zigbee setup">
      <div className="flex items-start gap-3 p-4">
        <span className={`grid size-9 shrink-0 place-items-center rounded-lg ${commissioning ? "bg-[color-mix(in_srgb,var(--success)_14%,transparent)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
          {commissioning ? <RadioTower className="size-4 animate-pulse" /> : <ShieldCheck className="size-4" />}
        </span>
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
            <b className="text-[11px]">Zigbee network</b>
            <span className="text-[9px] capitalize text-[var(--text-muted)]">{status.state}</span>
          </div>
          <p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{status.detail}</p>
          <div className="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-[9px] text-[var(--text-muted)]">
            <span>Channel {status.channel}</span>
            <span>{status.discovered_devices} waiting for a room</span>
            {commissioning && <span aria-live="polite">Closes in {remaining}s</span>}
          </div>
        </div>
      </div>
      <div className="flex items-center justify-between gap-3 border-t border-[var(--separator)] px-4 py-3">
        <span className="min-w-0 truncate text-[9px] text-[var(--text-muted)]" title={status.transport}>{status.transport}</span>
        {commissioning ? (
          <button
            type="button"
            className="inline-flex h-9 shrink-0 items-center justify-center gap-2 rounded-md border border-[var(--separator)] px-3 text-[10px] font-semibold text-[var(--text)] transition hover:bg-[var(--surface-muted)] disabled:opacity-50"
            disabled={busy}
            onClick={() => stop.mutate()}
          >
            {stop.isPending ? <LoaderCircle className="size-3 animate-spin" /> : <Square className="size-3" />}
            Close pairing
          </button>
        ) : failed ? (
          <button
            type="button"
            className="inline-flex h-9 shrink-0 items-center justify-center gap-2 rounded-md border border-[color-mix(in_srgb,var(--danger)_35%,var(--separator))] bg-[color-mix(in_srgb,var(--danger)_8%,transparent)] px-3 text-[10px] font-semibold text-[var(--danger)] transition hover:brightness-110 disabled:opacity-50"
            disabled={busy}
            onClick={() => setConfirmFormation(true)}
          >
            <TriangleAlert className="size-3" />
            Create network
          </button>
        ) : (
          <button
            type="button"
            className={`inline-flex h-9 shrink-0 items-center justify-center gap-2 rounded-md px-3 text-[10px] font-semibold transition disabled:cursor-not-allowed ${ready ? "bg-[var(--accent)] text-white hover:brightness-110" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}
            disabled={!ready || busy}
            onClick={() => start.mutate({ duration_seconds: 180 })}
          >
            {start.isPending ? <LoaderCircle className="size-3 animate-spin" /> : <RadioTower className="size-3" />}
            Pair a device
          </button>
        )}
      </div>
      <ZigbeeBackupControls />
      {confirmFormation && (
        <div className="border-t border-[var(--separator)] bg-[color-mix(in_srgb,var(--danger)_6%,var(--surface))] px-4 py-3">
          <div className="flex items-start gap-2">
            <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-[var(--danger)]" />
            <p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">
              This replaces any Zigbee network stored on this coordinator. Devices on that network would need pairing again. Use this only for a new or intentionally reset radio.
            </p>
          </div>
          <div className="mt-3 flex justify-end gap-2">
            <button type="button" className="h-8 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold" onClick={() => setConfirmFormation(false)}>Cancel</button>
            <button
              type="button"
              className="inline-flex h-8 items-center gap-1.5 rounded-md bg-[var(--danger)] px-3 text-[9px] font-semibold text-white disabled:opacity-50"
              disabled={createNetwork.isPending}
              onClick={() => createNetwork.mutate(
                { confirmation: "CREATE NEW ZIGBEE NETWORK" },
                { onSuccess: () => setConfirmFormation(false) },
              )}
            >
              {createNetwork.isPending && <LoaderCircle className="size-3 animate-spin" />}
              Replace and create
            </button>
          </div>
        </div>
      )}
      {mutationError && (
        <p role="alert" className="m-0 border-t border-[var(--separator)] px-4 py-2.5 text-[9px] text-[var(--danger)]">
          The coordinator could not complete that Zigbee operation. Haven will keep reconnecting automatically.
        </p>
      )}
    </section>
  );
}
