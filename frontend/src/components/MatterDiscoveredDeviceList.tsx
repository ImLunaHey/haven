import { Radio, ScanSearch } from "lucide-react";
import type { MatterCommissionableNode } from "../types";

export default function MatterDiscoveredDeviceList({
  candidates,
  error,
  isSearching,
  onSelect,
  selectedId,
}: {
  candidates: MatterCommissionableNode[];
  error: boolean;
  isSearching: boolean;
  onSelect: (candidate: MatterCommissionableNode) => void;
  selectedId: string | null;
}) {
  return (
    <section className="grid min-w-0 gap-2" aria-labelledby="matter-nearby-title">
      <div className="flex items-center justify-between gap-3">
        <div>
          <h3 className="m-0 text-[10px] font-semibold" id="matter-nearby-title">Nearby and ready</h3>
          <p className="m-0 mt-0.5 text-[8px] text-[var(--text-muted)]">Devices appear while their pairing window is open.</p>
        </div>
        {isSearching && <span className="inline-flex shrink-0 items-center gap-1 text-[8px] text-[var(--text-muted)]"><ScanSearch className="size-3 animate-pulse" />Scanning</span>}
      </div>

      {candidates.length > 0 && (
        <div className="grid gap-1.5">
          {candidates.map((candidate) => (
            <button
              aria-pressed={selectedId === candidate.id}
              className={`flex min-w-0 items-center gap-3 rounded-lg border px-3 py-2.5 text-left transition ${selectedId === candidate.id ? "border-[var(--accent)] bg-[var(--accent-soft)]" : "border-[var(--separator)] bg-[var(--surface)] hover:border-[var(--separator-strong)]"}`}
              key={candidate.id}
              onClick={() => onSelect(candidate)}
              type="button"
            >
              <span className="grid size-8 shrink-0 place-items-center rounded-md bg-[var(--surface-muted)] text-[var(--accent)]"><Radio className="size-3.5" /></span>
              <span className="min-w-0 flex-1">
                <b className="block truncate text-[10px]">{candidate.name}</b>
                <small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">Ready for secure local pairing · discriminator {candidate.discriminator}</small>
              </span>
              <span className="shrink-0 text-[8px] font-semibold text-[var(--accent)]">{selectedId === candidate.id ? "Selected" : "Choose"}</span>
            </button>
          ))}
        </div>
      )}

      {!isSearching && candidates.length === 0 && !error && (
        <p className="m-0 rounded-lg border border-dashed border-[var(--separator)] bg-[var(--surface)] px-3 py-2.5 text-[9px] leading-relaxed text-[var(--text-muted)]">
          No open pairing windows yet. Haven keeps checking automatically.
        </p>
      )}
      {error && (
        <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2.5 text-[9px] text-[var(--danger)]">
          Local discovery is temporarily unavailable. Haven will retry automatically.
        </p>
      )}
    </section>
  );
}
