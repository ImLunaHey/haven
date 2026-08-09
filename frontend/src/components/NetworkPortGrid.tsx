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

export default function NetworkPortGrid({
  ports,
  onSelectPort,
}: {
  ports: NetworkPort[];
  onSelectPort?: (port: NetworkPort) => void;
}) {
  if (!ports.length) return null;

  return (
    <div className="mt-4 border-t border-[var(--separator)] pt-3">
      <div className="mb-2 flex items-center justify-between text-[11px] text-[var(--text-muted)]">
        <span className="font-medium text-[var(--text)]">Ports</span>
        <span>{ports.filter((port) => port.up).length} active</span>
      </div>
      <ul className="flex flex-wrap gap-1.5">
        {ports.map((port) => (
          <li
            key={port.index}
            className="size-11"
          >
            <button
              type="button"
              aria-label={portLabel(port)}
              title={portLabel(port)}
              onClick={(event) => {
                event.stopPropagation();
                onSelectPort?.(port);
              }}
              className={`grid size-11 grid-cols-2 content-center rounded-md border px-1.5 py-1 text-left transition hover:border-[var(--accent)] ${
                port.up
                  ? "border-emerald-500/25 bg-emerald-500/8"
                  : "border-[var(--separator)] bg-[var(--surface-muted)]"
              }`}
            >
              <span className="text-[10px] font-semibold tabular-nums text-[var(--text)]">{port.index}</span>
              <span className={`ml-auto size-1.5 rounded-full ${port.up ? "bg-emerald-500" : "bg-[var(--text-faint)]"}`} />
              <span className="col-span-2 mt-0.5 flex items-center text-[8px] leading-none text-[var(--text-muted)]">
                {port.up ? formatPortSpeed(port.speed_mbps) : "—"}
                {port.poe_enabled && <Zap className="ml-auto size-2.5 text-amber-500" aria-hidden="true" />}
              </span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
