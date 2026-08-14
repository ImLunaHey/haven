import { useCallback, useMemo } from "react";
import type { Capability, HistoryPoint } from "../types";
import { formatCapabilityHistoryAxisTime } from "./capabilityHistoryFormat";
import { capabilityHistoryHoldsLastValue, historyChartData, recordingReasonLabel, recordingReasonLabels } from "./historyChartData";
import TimeSeriesChart from "./TimeSeriesChart";
import { formatCapabilityNumber } from "../capabilityValueFormat";
export default function MiniChart({
  capability,
  range = "24h",
  points,
}: {
  capability: Capability;
  range?: string;
  points: HistoryPoint[];
}) {
  const holdsLastValue = capabilityHistoryHoldsLastValue(capability.kind);
  const data = useMemo(
    () => historyChartData(points.slice(-400), range, holdsLastValue).map((point) => ({
      ...point,
      time: formatCapabilityHistoryAxisTime(point.timestamp, range),
    })),
    [holdsLastValue, points, range],
  );
  const continuity = points.filter((point) => point.recording_state === "missing" || point.recording_state === "reconstructed");
  const reasons = recordingReasonLabels(continuity);
  const series = useMemo(() => [
    {
      id: "recorded",
      label: "Recorded",
      color: "#3478f6",
      area: true,
      areaBaseline: "data-min" as const,
      curve: holdsLastValue ? "step-after" as const : undefined,
      data: data.map((point) => ({
        id: `recorded-${point.timestamp}`,
        timestamp: new Date(point.timestamp),
        value: point.recorded_value,
        detail: point.recording_state === "missing"
          ? recordingReasonLabel(point.missing_reason)
          : point.recording_state === "reconstructed"
          ? point.recovered_change == null
            ? "Cumulative change recovered"
            : `${point.recovered_change.toFixed(2)}${capability.unit ?? ""} recovered`
          : point.value == null
          ? "No value"
          : formatCapabilityNumber(point.value, capability.unit),
      })),
    },
    {
      id: "estimated",
      label: "Estimated",
      color: "var(--warning)",
      dashed: true,
      data: data.map((point) => ({ id: `estimated-${point.timestamp}`, timestamp: new Date(point.timestamp), value: point.estimated_value })),
    },
  ], [capability.unit, data, holdsLastValue]);
  const formatX = useCallback((timestamp: Date) => formatCapabilityHistoryAxisTime(timestamp.toISOString(), range), [range]);
  const formatY = useCallback((value: number) => formatCapabilityNumber(value, capability.unit), [capability.unit]);
  return (
    <div className="chart mt-[15px]">
      <TimeSeriesChart ariaLabel={`${capability.name} history`} ariaDescription="Recorded readings and reconstructed estimates over time." formatX={formatX} formatY={formatY} height={260} hideAxes series={series} />
      {continuity.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-x-3 gap-y-1 text-[9px] text-[var(--text-muted)]" aria-label="Recording continuity">
          {reasons.length > 0 && <span>Gap · {reasons.join(" · ")}</span>}
          {continuity.some((point) => point.recording_state === "reconstructed") && <span className="text-[var(--warning)]">Dashed marker · cumulative change recovered</span>}
        </div>
      )}
    </div>
  );
}
