import { Cable, Router, Server, Wifi } from "lucide-react";
import type { NetworkInfrastructure, NetworkPort } from "../types";
import { formatDataRate, formatNetworkKind, formatUptime } from "../network";
import NetworkPortGrid from "./NetworkPortGrid";

export default function NetworkDeviceCard({
  device,
  onOpen,
  onPortOpen,
}: {
  device: NetworkInfrastructure;
  onOpen?: () => void;
  onPortOpen?: (port: NetworkPort) => void;
}) {
  const Icon =
    device.kind === "gateway"
      ? Router
      : device.kind === "switch"
        ? Cable
        : device.kind === "access_point"
          ? Wifi
          : Server;

  return (
    <article
      className={`min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm transition ${onOpen ? "cursor-pointer hover:border-[color-mix(in_srgb,var(--accent)_45%,var(--separator))] hover:bg-[var(--surface-hover)]" : ""}`}
      role={onOpen ? "button" : undefined}
      tabIndex={onOpen ? 0 : undefined}
      aria-label={onOpen ? `Open ${device.name} details` : undefined}
      onClick={onOpen}
      onKeyDown={(event) => {
        if (onOpen && (event.key === "Enter" || event.key === " ")) {
          event.preventDefault();
          onOpen();
        }
      }}
    >
      <div className="flex items-start gap-3">
        <span className="grid size-10 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]">
          <Icon className="size-5" />
        </span>
        <div className="min-w-0 flex-1">
          <div className="flex items-center justify-between gap-3">
            <h2 className="truncate text-sm font-semibold text-[var(--text)]">
              {device.name}
            </h2>
            <span className="inline-flex shrink-0 items-center gap-1.5 text-[11px] text-[var(--text-muted)]">
              <i
                className={`size-1.5 rounded-full ${device.online ? "bg-emerald-500" : "bg-rose-500"}`}
              />
              {device.online ? "Online" : "Offline"}
            </span>
          </div>
          <p className="mt-0.5 truncate text-xs text-[var(--text-muted)]">
            {device.model} · {formatNetworkKind(device.kind)}
          </p>
        </div>
      </div>
      <dl className="mt-4 grid grid-cols-2 gap-x-4 gap-y-3 border-t border-[var(--separator)] pt-3 text-xs">
        <div>
          <dt className="text-[var(--text-muted)]">Clients</dt>
          <dd className="mt-0.5 font-medium text-[var(--text)]">
            {device.client_count}
          </dd>
        </div>
        <div>
          <dt className="text-[var(--text-muted)]">Uptime</dt>
          <dd className="mt-0.5 font-medium text-[var(--text)]">
            {formatUptime(device.uptime_seconds)}
          </dd>
        </div>
        <div>
          <dt className="text-[var(--text-muted)]">Traffic</dt>
          <dd className="mt-0.5 font-medium text-[var(--text)]">
            ↓ {formatDataRate(device.download_bps)}
          </dd>
        </div>
        <div>
          <dt className="text-[var(--text-muted)]">PoE output</dt>
          <dd className="mt-0.5 font-medium text-[var(--text)]">
            {device.poe_power_w.toFixed(1)} W
          </dd>
        </div>
      </dl>
      <NetworkPortGrid ports={device.ports} onSelectPort={onPortOpen} />
      <div className="mt-3 flex items-center justify-between gap-3 text-[11px] text-[var(--text-muted)]">
        <span>{device.ip_address ?? "Address unavailable"}</span>
        <span className="truncate">{device.firmware ?? "Firmware unavailable"}</span>
      </div>
    </article>
  );
}
