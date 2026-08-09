import { ArrowDown, ArrowUp, Cable, Clock, Network, Wifi, X } from "lucide-react";
import { useEffect } from "react";
import { formatDataRate, formatUptime } from "../network";
import type { NetworkClient } from "../types";

export default function NetworkClientModal({
  client,
  onClose,
}: {
  client: NetworkClient;
  onClose: () => void;
}) {
  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [onClose]);

  const wired = client.connection === "wired";
  const ConnectionIcon = wired ? Cable : Wifi;

  return (
    <div className="fixed inset-0 z-60 grid place-items-center p-4 max-[720px]:items-end max-[720px]:p-0" role="presentation">
      <button className="absolute inset-0 border-0 bg-black/45 backdrop-blur-[2px]" aria-label="Close client details" onClick={onClose} />
      <section className="relative z-1 w-full max-w-lg overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-[720px]:rounded-b-none" role="dialog" aria-modal="true" aria-labelledby="network-client-title">
        <header className="flex items-center gap-3 border-b border-[var(--separator)] p-4">
          <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><ConnectionIcon className="size-5" /></span>
          <div className="min-w-0 flex-1">
            <h2 id="network-client-title" className="m-0 truncate text-base font-semibold">{client.name}</h2>
            <p className="m-0 mt-0.5 truncate text-[11px] text-[var(--text-muted)]">{client.vendor ?? "Unknown vendor"} · <span className="capitalize">{client.connection}</span></p>
          </div>
          <button className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} aria-label="Close"><X className="size-4" /></button>
        </header>

        <div className="p-4">
          <div className="grid grid-cols-2 overflow-hidden rounded-lg border border-[var(--separator)]">
            <div className="border-b border-r border-[var(--separator)] p-3">
              <strong className="flex items-center gap-1.5 text-xs"><ArrowDown className="size-3 text-emerald-500" />{formatDataRate(client.download_bps)}</strong>
              <small className="text-[9px] text-[var(--text-muted)]">Download</small>
            </div>
            <div className="border-b border-[var(--separator)] p-3">
              <strong className="flex items-center gap-1.5 text-xs"><ArrowUp className="size-3 text-[var(--accent)]" />{formatDataRate(client.upload_bps)}</strong>
              <small className="text-[9px] text-[var(--text-muted)]">Upload</small>
            </div>
            <div className="border-r border-[var(--separator)] p-3">
              <strong className="block text-xs">{client.signal_dbm == null ? "Wired" : `${client.signal_dbm} dBm`}</strong>
              <small className="text-[9px] text-[var(--text-muted)]">{wired ? "Connection" : "Wi-Fi signal"}</small>
            </div>
            <div className="p-3">
              <strong className="block text-xs">{formatUptime(client.uptime_seconds)}</strong>
              <small className="text-[9px] text-[var(--text-muted)]">Uptime</small>
            </div>
          </div>

          <dl className="mt-4 grid grid-cols-2 gap-x-6 gap-y-4 rounded-lg bg-[var(--surface-muted)] p-4 text-xs max-sm:grid-cols-1">
            <div><dt className="flex items-center gap-1.5 text-[var(--text-muted)]"><Network className="size-3" />IP address</dt><dd className="mt-1 font-medium">{client.ip_address ?? "Unavailable"}</dd></div>
            <div><dt className="flex items-center gap-1.5 text-[var(--text-muted)]"><ConnectionIcon className="size-3" />Connected via</dt><dd className="mt-1 font-medium">{client.connected_to ?? "Direct connection"}</dd></div>
            <div><dt className="text-[var(--text-muted)]">Network</dt><dd className="mt-1 font-medium">{client.network ?? "Default network"}</dd></div>
            <div><dt className="flex items-center gap-1.5 text-[var(--text-muted)]"><Clock className="size-3" />Status</dt><dd className="mt-1 font-medium text-emerald-500">Connected now</dd></div>
          </dl>

          <p className="mb-0 mt-4 text-[10px] text-[var(--text-muted)]">Live telemetry updates automatically from your local UniFi controller.</p>
        </div>
      </section>
    </div>
  );
}
