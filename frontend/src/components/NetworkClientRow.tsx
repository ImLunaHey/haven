import { Cable, Wifi } from "lucide-react";
import type { NetworkClient } from "../types";
import { formatDataRate, formatUptime } from "../network";

export default function NetworkClientRow({ client }: { client: NetworkClient }) {
  const wired = client.connection === "wired";
  return (
    <article className="grid min-w-0 grid-cols-[minmax(0,1.3fr)_minmax(120px,.8fr)_minmax(110px,.7fr)_auto] items-center gap-4 border-b border-[var(--separator)] px-4 py-3 last:border-b-0 max-md:grid-cols-[minmax(0,1fr)_auto]">
      <div className="flex min-w-0 items-center gap-3">
        <span className="grid size-8 shrink-0 place-items-center rounded-md bg-[var(--surface-muted)] text-[var(--text-muted)]">
          {wired ? <Cable className="size-4" /> : <Wifi className="size-4" />}
        </span>
        <div className="min-w-0">
          <h3 className="truncate text-sm font-medium text-[var(--text)]">
            {client.name}
          </h3>
          <p className="truncate text-[11px] text-[var(--text-muted)]">
            {client.vendor ?? "Unknown vendor"} · {client.ip_address ?? "No address"}
          </p>
        </div>
      </div>
      <div className="min-w-0 max-md:hidden">
        <p className="truncate text-xs font-medium text-[var(--text)]">
          {client.connected_to ?? "Direct connection"}
        </p>
        <p className="truncate text-[11px] text-[var(--text-muted)]">
          {client.network ?? "Default network"}
        </p>
      </div>
      <div className="max-md:hidden">
        <p className="text-xs font-medium text-[var(--text)]">
          ↓ {formatDataRate(client.download_bps)}
        </p>
        <p className="text-[11px] text-[var(--text-muted)]">
          ↑ {formatDataRate(client.upload_bps)}
        </p>
      </div>
      <div className="text-right">
        <p className="text-xs font-medium capitalize text-[var(--text)]">
          {client.connection}
        </p>
        <p className="text-[11px] text-[var(--text-muted)]">
          {client.signal_dbm == null
            ? formatUptime(client.uptime_seconds)
            : `${client.signal_dbm} dBm`}
        </p>
      </div>
    </article>
  );
}
