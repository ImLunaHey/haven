import { Cable, LoaderCircle, ShieldCheck, X } from "lucide-react";
import { useEffect, useState } from "react";
import { useCreateUpnpPortMapping } from "../queries/useCreateUpnpPortMapping";
import type { UpnpGateway, UpnpPortProtocol } from "../types";

export default function UpnpPortMappingDialog({
  gateway,
  onClose,
}: {
  gateway: UpnpGateway;
  onClose: () => void;
}) {
  const create = useCreateUpnpPortMapping();
  const [protocol, setProtocol] = useState<UpnpPortProtocol>("tcp");
  const [externalPort, setExternalPort] = useState(8096);
  const [internalPort, setInternalPort] = useState(8096);
  const [internalClient, setInternalClient] = useState(gateway.local_address ?? "");
  const [description, setDescription] = useState("Haven");
  const [leaseSeconds, setLeaseSeconds] = useState(0);
  const [remoteHost, setRemoteHost] = useState("");
  const valid = externalPort > 0 && externalPort <= 65_535 && internalPort > 0 && internalPort <= 65_535 && /^(?:\d{1,3}\.){3}\d{1,3}$/.test(internalClient.trim()) && description.trim().length <= 64 && leaseSeconds >= 0 && leaseSeconds <= 604_800;

  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !create.isPending) onClose();
    };
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [create.isPending, onClose]);

  return (
    <div className="fixed inset-0 z-70 grid place-items-center p-4 max-sm:items-end max-sm:p-0" role="presentation">
      <button aria-label="Close port mapping" className="absolute inset-0 border-0 bg-black/50 backdrop-blur-[2px]" disabled={create.isPending} onClick={onClose} type="button" />
      <section aria-labelledby="port-mapping-title" aria-modal="true" className="relative z-1 max-h-[92vh] w-full max-w-xl overflow-y-auto rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-sm:max-h-[94vh] max-sm:rounded-b-none" role="dialog">
        <header className="flex items-center gap-3 border-b border-[var(--separator)] p-4">
          <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Cable className="size-5" /></span>
          <div className="min-w-0 flex-1"><h2 className="m-0 truncate text-base font-semibold" id="port-mapping-title">Open a local service</h2><p className="m-0 mt-0.5 truncate text-[10px] text-[var(--text-muted)]">{gateway.name}</p></div>
          <button aria-label="Close" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" disabled={create.isPending} onClick={onClose} type="button"><X className="size-4" /></button>
        </header>
        <form
          className="grid gap-4 p-4"
          onSubmit={(event) => {
            event.preventDefault();
            if (!valid) return;
            create.mutate({
              gatewayId: gateway.id,
              input: {
                remote_host: remoteHost.trim() || null,
                external_port: externalPort,
                protocol,
                internal_port: internalPort,
                internal_client: internalClient.trim(),
                enabled: true,
                description: description.trim(),
                lease_seconds: leaseSeconds,
              },
            }, { onSuccess: onClose });
          }}
        >
          <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
            <label className="grid gap-1.5 text-[10px] text-[var(--text-muted)]">Name<input aria-label="Mapping name" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)]" maxLength={64} onChange={(event) => setDescription(event.target.value)} value={description} /></label>
            <fieldset className="grid gap-1.5"><legend className="mb-1.5 text-[10px] text-[var(--text-muted)]">Protocol</legend><div className="grid grid-cols-2 rounded-md bg-[var(--surface-muted)] p-1">{(["tcp", "udp"] as const).map((value) => <button aria-pressed={protocol === value} className={`min-h-8 rounded text-[10px] font-semibold uppercase ${protocol === value ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "text-[var(--text-muted)]"}`} key={value} onClick={() => setProtocol(value)} type="button">{value}</button>)}</div></fieldset>
          </div>
          <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
            <label className="grid gap-1.5 text-[10px] text-[var(--text-muted)]">Public port<input aria-label="Public port" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)]" max={65_535} min={1} onChange={(event) => setExternalPort(event.target.valueAsNumber)} type="number" value={Number.isFinite(externalPort) ? externalPort : ""} /></label>
            <label className="grid gap-1.5 text-[10px] text-[var(--text-muted)]">Device port<input aria-label="Device port" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)]" max={65_535} min={1} onChange={(event) => setInternalPort(event.target.valueAsNumber)} type="number" value={Number.isFinite(internalPort) ? internalPort : ""} /></label>
          </div>
          <label className="grid gap-1.5 text-[10px] text-[var(--text-muted)]">Device IPv4 address<input aria-label="Device IPv4 address" autoComplete="off" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 font-mono text-xs text-[var(--text)]" onChange={(event) => setInternalClient(event.target.value)} placeholder="10.0.0.20" value={internalClient} /></label>
          <details className="rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3"><summary className="cursor-pointer text-[10px] font-semibold">Advanced exposure</summary><div className="mt-3 grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[10px] text-[var(--text-muted)]">Allowed remote address<input aria-label="Allowed remote address" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-xs" onChange={(event) => setRemoteHost(event.target.value)} placeholder="Any address" value={remoteHost} /></label><label className="grid gap-1.5 text-[10px] text-[var(--text-muted)]">Lease seconds<input aria-label="Lease seconds" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs" max={604_800} min={0} onChange={(event) => setLeaseSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(leaseSeconds) ? leaseSeconds : ""} /></label></div></details>
          <div className="flex gap-3 rounded-lg bg-[color-mix(in_srgb,var(--warning)_8%,var(--surface-muted))] p-3"><ShieldCheck className="mt-0.5 size-4 shrink-0 text-[var(--warning)]" /><p className="m-0 text-[10px] leading-relaxed text-[var(--text-muted)]">This changes your gateway firewall. Haven limits targets to private local IPv4 addresses and records every change in household activity.</p></div>
          {create.isError && <p className="m-0 rounded-md bg-[color-mix(in_srgb,var(--danger)_10%,transparent)] p-3 text-[10px] text-[var(--danger)]" role="alert">{create.error.message}</p>}
          <footer className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-md border border-[var(--separator)] px-4 text-xs font-medium" disabled={create.isPending} onClick={onClose} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-md bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={!valid || create.isPending} type="submit">{create.isPending && <LoaderCircle className="size-4 animate-spin" />}Open port</button></footer>
        </form>
      </section>
    </div>
  );
}
