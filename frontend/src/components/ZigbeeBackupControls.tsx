import { Download, FileUp, LoaderCircle, ShieldCheck, TriangleAlert } from "lucide-react";
import { useRef, useState } from "react";
import { useExportZigbeeBackup } from "../queries/useExportZigbeeBackup";
import { useRestoreZigbeeNetwork } from "../queries/useRestoreZigbeeNetwork";
import { useZigbeeBackupStatusQuery } from "../queries/useZigbeeBackupStatusQuery";

export default function ZigbeeBackupControls() {
  const status = useZigbeeBackupStatusQuery();
  const exportBackup = useExportZigbeeBackup();
  const restore = useRestoreZigbeeNetwork();
  const input = useRef<HTMLInputElement>(null);
  const [restoreFile, setRestoreFile] = useState<File | null>(null);

  const download = () => {
    exportBackup.mutate(undefined, {
      onSuccess: (blob) => {
        const url = URL.createObjectURL(blob);
        const anchor = document.createElement("a");
        anchor.href = url;
        anchor.download = "haven-zigbee-network.json";
        anchor.click();
        URL.revokeObjectURL(url);
      },
    });
  };

  return (
    <div className="border-t border-[var(--separator)] px-4 py-3">
      <div className="flex items-start gap-2.5">
        <ShieldCheck className="mt-0.5 size-3.5 shrink-0 text-[var(--success)]" />
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <b className="block text-[10px]">Network recovery</b>
              <span className="text-[9px] text-[var(--text-muted)]">
                {status.data?.available
                  ? `Recovery copy ${status.data.network_fingerprint ?? "ready"}`
                  : "A recovery copy is created before Haven forms a network."}
              </span>
            </div>
            <div className="flex gap-1.5">
              <button
                type="button"
                className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[var(--separator)] px-2.5 text-[9px] font-semibold disabled:opacity-45"
                disabled={!status.data?.available || exportBackup.isPending}
                onClick={download}
              >
                {exportBackup.isPending ? <LoaderCircle className="size-3 animate-spin" /> : <Download className="size-3" />}
                Download
              </button>
              <button
                type="button"
                className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[var(--separator)] px-2.5 text-[9px] font-semibold disabled:opacity-45"
                disabled={restore.isPending}
                onClick={() => input.current?.click()}
              >
                <FileUp className="size-3" />
                Restore
              </button>
              <input
                ref={input}
                className="sr-only"
                type="file"
                accept="application/json,.json"
                aria-label="Choose Zigbee network backup"
                onChange={(event) => setRestoreFile(event.target.files?.[0] ?? null)}
              />
            </div>
          </div>
        </div>
      </div>
      {restoreFile && (
        <div className="mt-3 rounded-md bg-[color-mix(in_srgb,var(--danger)_7%,var(--surface-muted))] p-3">
          <div className="flex items-start gap-2 text-[9px] leading-relaxed text-[var(--text-muted)]">
            <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-[var(--danger)]" />
            Restoring {restoreFile.name} replaces the network on this coordinator. Only devices from that recovery copy will reconnect.
          </div>
          <div className="mt-2 flex justify-end gap-2">
            <button type="button" className="h-8 rounded-md px-3 text-[9px] font-semibold" onClick={() => setRestoreFile(null)}>Cancel</button>
            <button
              type="button"
              className="inline-flex h-8 items-center gap-1.5 rounded-md bg-[var(--danger)] px-3 text-[9px] font-semibold text-white disabled:opacity-50"
              disabled={restore.isPending}
              onClick={() => restore.mutate(restoreFile, { onSuccess: () => setRestoreFile(null) })}
            >
              {restore.isPending && <LoaderCircle className="size-3 animate-spin" />}
              Restore network
            </button>
          </div>
        </div>
      )}
      {(status.isError || exportBackup.isError || restore.isError) && (
        <p role="alert" className="m-0 mt-2 text-[9px] text-[var(--danger)]">
          The recovery operation could not be completed. Check the file and coordinator status.
        </p>
      )}
    </div>
  );
}
