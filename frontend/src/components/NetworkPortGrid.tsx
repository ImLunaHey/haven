import { Zap } from "lucide-react";
import { formatPortSpeed } from "../network";
import type { NetworkPort } from "../types";

function portLabel(port: NetworkPort): string {
  const details = [
    `Port ${port.index}`,
    port.up ? "up" : "down",
    port.speed_mbps ? `${port.speed_mbps} megabits per second` : null,
    port.poe_power_w != null ? `PoE ${port.poe_power_w.toFixed(1)} watts` : null,
    port.client_name,
  ].filter(Boolean);
  return details.join(", ");
}

export default function NetworkPortGrid({ ports }: { ports: NetworkPort[] }) {
  if (!ports.length) return null;

  return (
    <div className="mt-4 border-t border-[var(--separator)] pt-3">
      <div className="mb-2 flex items-center justify-between text-[11px] text-[var(--text-muted)]">
        <span className="font-medium text-[var(--text)]">Ports</span>
        <span>{ports.filter((port) => port.up).length} active</span>
      </div>
      <ul className="grid grid-cols-4 gap-1.5 max-sm:grid-cols-3">
        {ports.map((port) => (
          <li
            key={port.index}
            aria-label={portLabel(port)}
            title={portLabel(port)}
            className={`min-w-0 rounded-md border px-2 py-1.5 ${
              port.up
                ? "border-emerald-500/25 bg-emerald-500/8"
                : "border-[var(--separator)] bg-[var(--surface-muted)]"
            }`}
          >
            <div className="flex items-center justify-between gap-1">
              <span className="text-[11px] font-semibold tabular-nums text-[var(--text)]">
                {port.index}
              </span>
              <span className={`size-1.5 rounded-full ${port.up ? "bg-emerald-500" : "bg-[var(--text-faint)]"}`} />
            </div>
            <div className="mt-1 flex min-w-0 items-center gap-1 text-[9px] leading-none text-[var(--text-muted)]">
              <span>{formatPortSpeed(port.speed_mbps)}</span>
              {port.poe_enabled && (
                <span className="ml-auto inline-flex items-center gap-0.5 text-amber-500">
                  <Zap className="size-2.5" aria-hidden="true" />
                  {port.poe_power_w != null && port.poe_power_w > 0
                    ? port.poe_power_w.toFixed(1)
                    : "PoE"}
                </span>
              )}
            </div>
            <p className="mt-1.5 truncate text-[9px] leading-none text-[var(--text-muted)]">
              {port.client_name ?? port.name}
            </p>
          </li>
        ))}
      </ul>
    </div>
  );
}
