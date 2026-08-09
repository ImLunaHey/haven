import { ArrowDown, ArrowUp, Cable, Router, Wifi, X, Zap } from "lucide-react";
import { useEffect } from "react";
import { formatDataRate, formatNetworkKind, formatPortSpeed, formatUptime } from "../network";
import type { NetworkClient, NetworkInfrastructure, NetworkPort } from "../types";
import NetworkClientRow from "./NetworkClientRow";

export default function NetworkDeviceModal({
  device,
  selectedPort,
  clients,
  onSelectPort,
  onClose,
}: {
  device: NetworkInfrastructure;
  selectedPort: NetworkPort | null;
  clients: NetworkClient[];
  onSelectPort: (port: NetworkPort | null) => void;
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

  const Icon = device.kind === "gateway" ? Router : device.kind === "access_point" ? Wifi : Cable;
  return (
    <div className="fixed inset-0 z-50 grid place-items-center p-4 max-[720px]:items-end max-[720px]:p-0" role="presentation">
      <button className="absolute inset-0 border-0 bg-black/45 backdrop-blur-[2px]" aria-label="Close network details" onClick={onClose} />
      <section className="relative z-1 max-h-[min(760px,90vh)] w-full max-w-2xl overflow-y-auto rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-[720px]:max-h-[88vh] max-[720px]:rounded-b-none" role="dialog" aria-modal="true" aria-labelledby="network-device-title">
        <header className="sticky top-0 z-2 mb-0 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg">
          <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Icon className="size-5" /></span>
          <div className="min-w-0 flex-1">
            <h2 id="network-device-title" className="m-0 truncate text-base font-semibold">{device.name}</h2>
            <p className="m-0 mt-0.5 text-[11px] text-[var(--text-muted)]">{device.model} · {formatNetworkKind(device.kind)}</p>
          </div>
          <button className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} aria-label="Close"><X className="size-4" /></button>
        </header>

        <div className="p-4">
          <div className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] max-sm:grid-cols-2">
            {[
              ["Status", device.online ? "Online" : "Offline"],
              ["Clients", String(device.client_count)],
              ["Uptime", formatUptime(device.uptime_seconds)],
              ["PoE output", `${device.poe_power_w.toFixed(1)} W`],
            ].map(([label, value]) => (
              <div key={label} className="border-r border-[var(--separator)] p-3 last:border-r-0 max-sm:border-b max-sm:[&:nth-child(2)]:border-r-0 max-sm:[&:nth-last-child(-n+2)]:border-b-0">
                <strong className="block text-xs">{value}</strong>
                <small className="text-[9px] text-[var(--text-muted)]">{label}</small>
              </div>
            ))}
          </div>

          <dl className="mt-4 grid grid-cols-2 gap-x-6 gap-y-3 rounded-lg bg-[var(--surface-muted)] p-4 text-xs max-sm:grid-cols-1">
            <div><dt className="text-[var(--text-muted)]">IP address</dt><dd className="mt-1 font-medium">{device.ip_address ?? "Unavailable"}</dd></div>
            <div><dt className="text-[var(--text-muted)]">Firmware</dt><dd className="mt-1 font-medium">{device.firmware ?? "Unavailable"}</dd></div>
            <div><dt className="text-[var(--text-muted)]">Download</dt><dd className="mt-1 flex items-center gap-1 font-medium"><ArrowDown className="size-3 text-emerald-500" />{formatDataRate(device.download_bps)}</dd></div>
            <div><dt className="text-[var(--text-muted)]">Upload</dt><dd className="mt-1 flex items-center gap-1 font-medium"><ArrowUp className="size-3 text-[var(--accent)]" />{formatDataRate(device.upload_bps)}</dd></div>
          </dl>

          {device.ports.length > 0 && (
            <section className="mt-5">
              <div className="mb-2 flex items-center justify-between">
                <h3 className="m-0 text-xs font-semibold">Ports</h3>
                {selectedPort && <button className="text-[10px] text-[var(--accent)]" onClick={() => onSelectPort(null)}>Show all ports</button>}
              </div>
              <div className="flex flex-wrap gap-2">
                {device.ports.map((port) => (
                  <button
                    type="button"
                    key={port.index}
                    onClick={() => onSelectPort(port)}
                    aria-pressed={selectedPort?.index === port.index}
                    className={`flex min-w-14 items-center gap-2 rounded-md border px-2.5 py-2 text-left ${selectedPort?.index === port.index ? "border-[var(--accent)] bg-[var(--accent-soft)]" : "border-[var(--separator)] bg-[var(--surface-muted)]"}`}
                  >
                    <span className={`size-2 rounded-full ${port.up ? "bg-emerald-500" : "bg-[var(--text-muted)]"}`} />
                    <span><b className="block text-[10px]">{port.index}</b><small className="text-[8px] text-[var(--text-muted)]">{port.up ? formatPortSpeed(port.speed_mbps) : "Down"}</small></span>
                  </button>
                ))}
              </div>
            </section>
          )}

          {selectedPort && (
            <section className="mt-4 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-4" aria-label={`Port ${selectedPort.index} details`}>
              <div className="flex items-start justify-between gap-3">
                <div><p className="mb-1 text-[9px] font-bold uppercase tracking-wider text-[var(--text-muted)]">Port {selectedPort.index}</p><h3 className="m-0 text-sm">{selectedPort.client_name ?? selectedPort.name}</h3></div>
                <span className={`rounded-full px-2 py-1 text-[9px] font-medium ${selectedPort.up ? "bg-emerald-500/10 text-emerald-500" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}>{selectedPort.up ? "Active" : "Down"}</span>
              </div>
              <dl className="mt-4 grid grid-cols-3 gap-3 text-xs max-sm:grid-cols-2">
                <div><dt className="text-[var(--text-muted)]">Link speed</dt><dd className="mt-1 font-medium">{selectedPort.up ? formatPortSpeed(selectedPort.speed_mbps) : "—"}</dd></div>
                <div><dt className="text-[var(--text-muted)]">PoE</dt><dd className="mt-1 flex items-center gap-1 font-medium">{selectedPort.poe_enabled && <Zap className="size-3 text-amber-500" />}{selectedPort.poe_enabled ? selectedPort.poe_power_w != null ? `${selectedPort.poe_power_w.toFixed(1)} W` : "Enabled" : "Off"}</dd></div>
                <div><dt className="text-[var(--text-muted)]">Connected client</dt><dd className="mt-1 truncate font-medium">{selectedPort.client_name ?? "None"}</dd></div>
              </dl>
            </section>
          )}

          <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)]">
            <div className="flex items-center justify-between border-b border-[var(--separator)] px-4 py-3">
              <div>
                <h3 className="m-0 text-xs font-semibold">{device.kind === "gateway" ? "Clients through gateway" : "Directly connected clients"}</h3>
                <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">{clients.length} connected now</p>
              </div>
              <span className="inline-flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><i className="size-1.5 rounded-full bg-emerald-500" />Live</span>
            </div>
            {clients.length ? (
              clients.map((client) => <NetworkClientRow key={client.id} client={client} />)
            ) : (
              <p className="m-0 px-4 py-6 text-center text-[11px] text-[var(--text-muted)]">No clients are connected to this device.</p>
            )}
          </section>

          <footer className="mt-5 border-t border-[var(--separator)] pt-4">
            <p className="m-0 text-[10px] text-[var(--text-muted)]">Live telemetry updates automatically from your local UniFi controller.</p>
          </footer>
        </div>
      </section>
    </div>
  );
}
