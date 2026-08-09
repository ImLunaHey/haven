import { FileUp, LoaderCircle, ShieldAlert, Square } from "lucide-react";
import { useState } from "react";
import type { Device } from "../types";
import { useCancelZigbeeOta } from "../queries/useCancelZigbeeOta";
import { useStartZigbeeOta } from "../queries/useStartZigbeeOta";
import { useZigbeeOtaStatusQuery } from "../queries/useZigbeeOtaStatusQuery";

export default function DeviceFirmwareUpdate({ device }: { device: Device }) {
  const status = useZigbeeOtaStatusQuery(device.id);
  const start = useStartZigbeeOta(device.id);
  const cancel = useCancelZigbeeOta(device.id);
  const [file, setFile] = useState<File | null>(null);
  const active = status.data?.state === "offered";

  return (
    <section className="mt-5 rounded-lg border border-[var(--separator)]">
      <div className="flex flex-wrap items-start justify-between gap-3 border-b border-[var(--separator)] px-4 py-3">
        <div>
          <h3 className="m-0 text-xs font-semibold">Firmware</h3>
          <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Direct encrypted Zigbee OTA · local file only</p>
        </div>
        {active && (
          <button type="button" className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[var(--separator)] px-2.5 text-[9px] font-semibold" disabled={cancel.isPending} onClick={() => cancel.mutate()}>
            {cancel.isPending ? <LoaderCircle className="size-3 animate-spin" /> : <Square className="size-3" />}
            Cancel offer
          </button>
        )}
      </div>
      <div className="p-4">
        {status.isLoading ? (
          <p className="m-0 text-[10px] text-[var(--text-muted)]">Checking update status…</p>
        ) : (
          <>
            <div className="flex items-start gap-2.5">
              <ShieldAlert className="mt-0.5 size-4 shrink-0 text-[var(--text-muted)]" />
              <div className="min-w-0">
                <strong className="block text-[11px] capitalize">{status.data?.state ?? "Unavailable"}</strong>
                <p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{status.data?.detail ?? "Firmware status is unavailable."}</p>
                {status.data?.file_version !== null && status.data?.file_version !== undefined && (
                  <p className="m-0 mt-1 font-mono text-[8px] text-[var(--text-muted)]">Image {status.data.file_version} · manufacturer 0x{status.data.manufacturer_code?.toString(16).padStart(4, "0")}</p>
                )}
              </div>
            </div>
            {!active && (
              <div className="mt-3 flex flex-wrap items-center gap-2">
                <label className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md border border-[var(--separator)] px-2.5 text-[9px] font-semibold">
                  <FileUp className="size-3" />
                  Choose OTA image
                  <input className="sr-only" type="file" accept=".ota,application/octet-stream" aria-label="Choose Zigbee OTA image" onChange={(event) => setFile(event.target.files?.[0] ?? null)} />
                </label>
                {file && <span className="max-w-44 truncate text-[9px] text-[var(--text-muted)]">{file.name}</span>}
                {file && (
                  <button type="button" className="h-8 rounded-md bg-[var(--accent)] px-3 text-[9px] font-semibold text-white disabled:opacity-50" disabled={start.isPending} onClick={() => start.mutate(file, { onSuccess: () => setFile(null) })}>
                    {start.isPending ? "Validating…" : "Offer update"}
                  </button>
                )}
              </div>
            )}
          </>
        )}
        {(status.isError || start.isError || cancel.isError) && <p role="alert" className="m-0 mt-2 text-[9px] text-[var(--danger)]">Haven rejected this update. Use the exact OTA image published for this model.</p>}
      </div>
    </section>
  );
}
