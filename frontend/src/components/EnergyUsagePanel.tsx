import { ListFilter, MapPinned } from "lucide-react";
import { useState } from "react";
import { useManager } from "@lucid-softworks/dialog-manager";
import type { EnergyBreakdown, EnergyOverview } from "../types";
import EnergyBreakdownList from "./EnergyBreakdownList";
import EnergyMeterDetailModal from "./EnergyMeterDetailModal";
import { openHavenDialog } from "../dialogs";

type UsageScope = "devices" | "rooms";

export default function EnergyUsagePanel({ energy }: { energy: EnergyOverview }) {
  const dialogs = useManager();
  const [scope, setScope] = useState<UsageScope>("devices");
  const items = scope === "devices" ? energy.devices : energy.rooms;
  const openMeter = (meter: EnergyBreakdown) => {
    openHavenDialog(dialogs, {
      id: `energy-meter-${meter.id}`,
      ariaLabel: `${meter.name} energy meter details`,
      size: "xl",
      render: (close) => <EnergyMeterDetailModal deviceId={meter.id} name={meter.name} onClose={close} />,
    });
  };

  return (
    <section className="panel min-w-0 p-0" aria-label="Where power is going">
      <div className="border-b border-[var(--separator)] px-4 py-3.5">
        <div className="flex items-start justify-between gap-3">
          <div>
            <h2 className="m-0 text-sm font-semibold">Where power is going</h2>
            <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Live demand ranked by contribution</p>
          </div>
          <span className="rounded-full bg-[var(--success-soft)] px-2 py-1 text-[8px] font-semibold uppercase tracking-wide text-[var(--success)]">Live</span>
        </div>
        <div className="energy-usage-tabs mt-3 grid grid-cols-2 gap-1 rounded-lg bg-[var(--surface-muted)] p-1" aria-label="Usage grouping">
          <button aria-pressed={scope === "devices"} className={scope === "devices" ? "active" : ""} onClick={() => setScope("devices")} type="button"><ListFilter /> Devices</button>
          <button aria-pressed={scope === "rooms"} className={scope === "rooms" ? "active" : ""} onClick={() => setScope("rooms")} type="button"><MapPinned /> Rooms</button>
        </div>
      </div>
      <div className="px-4 pb-2">
        <EnergyBreakdownList
          embedded
          emptyMessage={scope === "devices" ? "No device-level power meters yet." : "Assign power meters to rooms to see this breakdown."}
          items={items}
          onOpenDetail={scope === "devices" ? openMeter : undefined}
          showHeader={false}
          title={scope === "devices" ? "Usage by device" : "Usage by room"}
        />
      </div>
    </section>
  );
}
