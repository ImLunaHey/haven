import { Cpu, LoaderCircle, ShieldCheck, TriangleAlert } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";
import { readNumberInput } from "../utils/inputNumbers";

type NetworkPath = "multi_admin" | "thread" | "wifi";

export default function MatterIntegrationForm({
  settings,
  onCancel,
  onSaved,
}: {
  settings: IntegrationSettings["matter"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [discoverySeconds, setDiscoverySeconds] = useState(settings.discovery_seconds);
  const [allowTestRoots, setAllowTestRoots] = useState(settings.allow_test_roots);
  const [paaRoots, setPaaRoots] = useState(settings.paa_roots);
  const [cdRoots, setCdRoots] = useState(settings.cd_roots);
  const [networkPath, setNetworkPath] = useState<NetworkPath>("multi_admin");
  const [threadDataset, setThreadDataset] = useState("");
  const [wifiSsid, setWifiSsid] = useState("");
  const [wifiPassword, setWifiPassword] = useState("");
  const fieldClass = "min-h-11 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none transition focus:border-[var(--accent)]";
  const attestationReady = allowTestRoots || Boolean(paaRoots.trim() && cdRoots.trim());
  const networkReady = networkPath === "multi_admin"
    || (networkPath === "thread" && (settings.thread_credentials_configured || Boolean(threadDataset.trim())))
    || (networkPath === "wifi" && (settings.wifi_credentials_configured || Boolean(wifiSsid.trim() && wifiPassword)));

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "matter",
      enabled,
      discovery_seconds: discoverySeconds,
      allow_test_roots: allowTestRoots,
      paa_roots: paaRoots.trim() === settings.paa_roots ? null : paaRoots.trim(),
      cd_roots: cdRoots.trim() === settings.cd_roots ? null : cdRoots.trim(),
      thread_dataset_hex: threadDataset.trim() || null,
      wifi_ssid: wifiSsid.trim() || null,
      wifi_password: wifiPassword || null,
    }, { onSuccess: onSaved });
  };

  return (
    <form className="grid gap-5 p-5" onSubmit={submit}>
      <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
        <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Cpu className="size-4.5" /></span>
        <span className="min-w-0 flex-1"><b className="block text-xs">Native Matter controller</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Create Haven’s local fabric and subscribe to devices without a cloud bridge.</small></span>
        <input className="peer sr-only" type="checkbox" checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />
        <span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" />
      </label>

      <section className="grid gap-3" aria-labelledby="matter-attestation-title">
        <div className="flex gap-3"><ShieldCheck className="mt-0.5 size-4 shrink-0 text-[var(--success)]" /><div><h3 id="matter-attestation-title" className="m-0 text-xs font-semibold">Device attestation</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Certified devices are checked against local CSA Product Attestation Authority and Certification Declaration roots.</p></div></div>
        <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
          <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">PAA roots directory<input className={fieldClass} value={paaRoots} onChange={(event) => setPaaRoots(event.target.value)} placeholder="data/matter/paa-roots" spellCheck={false} /></label>
          <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">CD signing roots directory<input className={fieldClass} value={cdRoots} onChange={(event) => setCdRoots(event.target.value)} placeholder="data/matter/cd-roots" spellCheck={false} /></label>
        </div>
        <label className="flex cursor-pointer items-start gap-3 rounded-lg border border-[color-mix(in_srgb,var(--warning)_35%,var(--separator))] bg-[color-mix(in_srgb,var(--warning)_7%,transparent)] p-3">
          <input className="mt-0.5 size-4 accent-[var(--warning)]" type="checkbox" checked={allowTestRoots} onChange={(event) => setAllowTestRoots(event.target.checked)} />
          <span><b className="block text-[10px]">Allow development test roots</b><small className="mt-1 block text-[9px] leading-relaxed text-[var(--text-muted)]">Only for uncertified development hardware. Leave this off for retail devices.</small></span>
        </label>
      </section>

      <section className="grid gap-3" aria-labelledby="matter-network-title">
        <div><h3 id="matter-network-title" className="m-0 text-xs font-semibold">First commissioning path</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Credentials stay in the local config and are never returned by the API.</p></div>
        <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Network path<select className={fieldClass} value={networkPath} onChange={(event) => setNetworkPath(event.target.value as NetworkPath)}><option value="multi_admin">Apple Home multi-admin / existing network</option><option value="thread">Provision a new Thread device</option><option value="wifi">Provision a new Wi-Fi device</option></select></label>
        {networkPath === "thread" && <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Thread operational dataset<input className={fieldClass} type="password" value={threadDataset} onChange={(event) => setThreadDataset(event.target.value)} placeholder={settings.thread_credentials_configured ? "Configured — leave blank to keep" : "Hex-encoded operational dataset"} autoComplete="off" /></label>}
        {networkPath === "wifi" && <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Wi-Fi name<input className={fieldClass} value={wifiSsid} onChange={(event) => setWifiSsid(event.target.value)} placeholder={settings.wifi_credentials_configured ? "Configured — enter to replace" : "SSID"} autoComplete="off" /></label><label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Wi-Fi password<input className={fieldClass} type="password" value={wifiPassword} onChange={(event) => setWifiPassword(event.target.value)} placeholder={settings.wifi_credentials_configured ? "Configured — leave blank to keep" : "Password"} autoComplete="new-password" /></label></div>}
        <label className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Local discovery window<input className={fieldClass} type="number" min={1} max={30} value={discoverySeconds} onChange={(event) => setDiscoverySeconds(readNumberInput(event.currentTarget, discoverySeconds))} /><small className="font-normal text-[8px] leading-relaxed">Seconds spent listening for open Matter pairing windows. Changes hot-reload from the config file.</small></label>
      </section>

      {!attestationReady && enabled && <p role="alert" className="m-0 flex gap-2 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]"><TriangleAlert className="size-4 shrink-0" />Production PAA and CD roots are required before Matter can be enabled.</p>}
      {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
      <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4">
        <button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button>
        <button className="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || discoverySeconds < 1 || discoverySeconds > 30 || (enabled && (!attestationReady || !networkReady))} type="submit">
          {update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Matter setup"}
        </button>
      </div>
    </form>
  );
}
