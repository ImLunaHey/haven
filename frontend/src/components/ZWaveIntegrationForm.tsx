import { KeyRound, LoaderCircle, RadioTower } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

export default function ZWaveIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["zwave"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [serialPort, setSerialPort] = useState(settings.serial_port);
  const [driverScript, setDriverScript] = useState(settings.driver_script);
  const [cacheDir, setCacheDir] = useState(settings.cache_dir);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "zwave",
      enabled,
      serial_port: serialPort.trim(),
      driver_script: driverScript.trim(),
      cache_dir: cacheDir.trim(),
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><RadioTower className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Direct Z-Wave controller</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Haven owns the USB radio, secure network, discovery, and commands. MQTT and a separately managed bridge are not required.</small></span>
      <input className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />
      <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
    </label>
    <div className="grid gap-4 sm:grid-cols-2">
      <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">USB serial port<input aria-label="Z-Wave serial port" className="min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" value={serialPort} onChange={(event) => setSerialPort(event.target.value)} placeholder="/dev/ttyACM0" spellCheck={false} /></label>
      <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Local cache directory<input aria-label="Z-Wave cache directory" className="min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" value={cacheDir} onChange={(event) => setCacheDir(event.target.value)} placeholder="data/zwave/cache" spellCheck={false} /></label>
    </div>
    <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Bundled driver script<input aria-label="Z-Wave driver script" className="min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" value={driverScript} onChange={(event) => setDriverScript(event.target.value)} placeholder="../zwave-driver/driver.mjs" spellCheck={false} /></label>
    <div className="flex items-start gap-3 rounded-lg bg-[var(--surface-muted)] p-3 text-[9px] leading-relaxed text-[var(--text-muted)]"><KeyRound className="mt-0.5 size-3.5 shrink-0 text-[var(--success)]" /><span>{settings.security_keys_configured ? "S2 Access Control, Authenticated, Unauthenticated, Long Range, and S0 network keys are configured locally." : "Enabling the controller generates every required S2, Long Range, and legacy S0 key locally. Keys are never returned to the browser."}</span></div>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && (!serialPort.trim() || !driverScript.trim() || !cacheDir.trim()))} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Z-Wave setup"}</button></div>
  </form>;
}
