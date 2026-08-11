import { Bluetooth, ChevronRight, Signal } from "lucide-react";
import { formatCapabilityStateValue } from "../devicePresentation";
import type { DiscoveredDevice } from "../types";

export default function NativeDiscoveryDevice({
  device,
  onReview,
}: {
  device: DiscoveredDevice;
  onReview: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onReview}
      className="grid w-full grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 border-0 border-b border-solid border-[var(--separator)] bg-transparent px-4 py-3 text-left last:border-b-0 hover:bg-[var(--surface-muted)] focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-[var(--accent)]"
    >
      <span className="grid size-9 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">
        <Bluetooth className="size-4" />
      </span>
      <div className="min-w-0">
        <b className="block truncate text-xs">{device.name}</b>
        <small className="mt-0.5 block truncate text-[10px] capitalize text-[var(--text-muted)]">
          {device.observations
            .slice(0, 3)
            .map(
              (observation) =>
                observation.kind.replaceAll("_", " ") +
                " " +
                formatCapabilityStateValue(observation.value, observation.unit),
            )
            .join(" · ")}
        </small>
      </div>
      <span className="flex items-center gap-2 text-[10px] text-[var(--text-muted)]">
        {typeof device.rssi === "number" && <><Signal className="size-3" />{device.rssi} dBm</>}
        <ChevronRight className="size-4" />
      </span>
    </button>
  );
}
