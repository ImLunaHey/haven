import { Archive, Download, LoaderCircle, ShieldAlert, Upload } from "lucide-react";
import { useRef, useState } from "react";
import { useCreateZWaveBackup } from "../queries/useCreateZWaveBackup";
import { useExportZWaveBackup } from "../queries/useExportZWaveBackup";
import { useRestoreZWaveBackup } from "../queries/useRestoreZWaveBackup";
import { useZWaveBackupStatusQuery } from "../queries/useZWaveBackupStatusQuery";

const restorePhrase = "RESTORE Z-WAVE NETWORK";

export default function ZWaveBackupControls() {
  const status = useZWaveBackupStatusQuery();
  const create = useCreateZWaveBackup();
  const download = useExportZWaveBackup();
  const restore = useRestoreZWaveBackup();
  const fileInput = useRef<HTMLInputElement>(null);
  const [file, setFile] = useState<File | null>(null);
  const [confirmation, setConfirmation] = useState("");
  const busy = create.isPending || download.isPending || restore.isPending;

  const performRestore = () => {
    if (!file || confirmation !== restorePhrase) return;
    restore.mutate(file, { onSuccess: () => { setFile(null); setConfirmation(""); } });
  };

  return <div className="border-t border-[var(--separator)] p-4">
    <div className="flex flex-wrap items-center gap-2">
      <span className="mr-auto inline-flex min-w-0 items-center gap-2 text-[9px] text-[var(--text-muted)]"><Archive className="size-3.5" />{status.data?.available ? `Encrypted controller backup · ${Math.ceil((status.data.bytes ?? 0) / 1024)} KB` : "No controller backup yet"}</span>
      <button className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={busy} onClick={() => create.mutate()} type="button">{create.isPending ? <LoaderCircle className="size-3 animate-spin" /> : <Archive className="size-3" />}Back up</button>
      <button className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={busy || !status.data?.available} onClick={() => download.mutate()} type="button"><Download className="size-3" />Export</button>
      <button className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={busy} onClick={() => fileInput.current?.click()} type="button"><Upload className="size-3" />Restore</button>
      <input ref={fileInput} className="sr-only" type="file" accept="application/json,.json" aria-label="Choose Z-Wave backup" onChange={(event) => setFile(event.target.files?.[0] ?? null)} />
    </div>
    {file && <div className="mt-3 rounded-lg border border-[color-mix(in_srgb,var(--danger)_32%,var(--separator))] bg-[color-mix(in_srgb,var(--danger)_6%,var(--surface))] p-3">
      <div className="flex items-start gap-2"><ShieldAlert className="mt-0.5 size-3.5 shrink-0 text-[var(--danger)]" /><p className="m-0 text-[9px] leading-relaxed text-[var(--text-muted)]">Restoring <b className="text-[var(--text)]">{file.name}</b> replaces the controller network. Type <b className="text-[var(--text)]">{restorePhrase}</b> to continue.</p></div>
      <div className="mt-3 flex flex-wrap gap-2"><input aria-label="Z-Wave restore confirmation" className="min-h-9 min-w-0 flex-1 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)]" value={confirmation} onChange={(event) => setConfirmation(event.target.value)} /><button className="min-h-9 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold" onClick={() => { setFile(null); setConfirmation(""); }} type="button">Cancel</button><button className="min-h-9 rounded-md bg-[var(--danger)] px-3 text-[9px] font-semibold text-white disabled:opacity-40" disabled={confirmation !== restorePhrase || restore.isPending} onClick={performRestore} type="button">{restore.isPending ? "Restoring…" : "Restore controller"}</button></div>
    </div>}
    {(create.isError || download.isError || restore.isError) && <p role="alert" className="m-0 mt-2 text-[9px] text-[var(--danger)]">The Z-Wave backup operation could not be completed safely.</p>}
  </div>;
}
