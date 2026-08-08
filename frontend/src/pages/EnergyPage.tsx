import { useCallback, useState } from "react";
import { Activity, BarChart3, BatteryCharging, Check } from "lucide-react";
import { displayValue, numericValue } from "../domain";
import type { HistoryPoint, Room } from "../types";
import Metric from "../components/Metric";
import MiniChart from "../components/MiniChart";
import Page from "../components/Page";
export default function EnergyPage({ rooms }: { rooms: Room[] }) {
  const capabilities = rooms.flatMap((r) =>
    r.devices.flatMap((d) => d.capabilities),
  );
  const power = capabilities.find((c) => c.kind === "power");
  const energy = capabilities.find((c) => c.kind === "energy");
  const [points, setPoints] = useState<HistoryPoint[]>([]);
  const capture = useCallback((items: HistoryPoint[]) => setPoints(items), []);
  const peak = points.length
    ? Math.max(...points.map((p) => p.value))
    : numericValue(power);
  const usageMessage = numericValue(power) > 3
    ? "Consumption is above the usual household baseline."
    : "Consumption is within the usual household baseline.";
  return (
    <Page title="Energy" sub="Understand your home without watching a meter">
      <div className="energy-metrics">
        <Metric
          icon={<BatteryCharging />}
          label="Live consumption"
          value={displayValue(power)}
        />
        <Metric
          icon={<Activity />}
          label="Energy today"
          value={displayValue(energy)}
        />
        <Metric
          icon={<BarChart3 />}
          label="Peak today"
          value={`${peak.toFixed(1)} kW`}
        />
      </div>
      <section className="panel energy-panel">
        <div className="energy-heading">
          <div>
            <small>LIVE CONSUMPTION</small>
            <h2>{displayValue(power)}</h2>
            <p>{usageMessage}</p>
          </div>
          <span className="energy-status">
            <Check /> Normal
          </span>
        </div>
        <MiniChart capability={power} onData={capture} />
      </section>
    </Page>
  );
}
