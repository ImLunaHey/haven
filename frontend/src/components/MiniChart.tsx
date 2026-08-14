import { useCallback, useEffect, useEffectEvent, useMemo } from "react";
import type { Capability, HistoryPoint } from "../types";
import { useHistoryQuery } from "../queries/useHistoryQuery";
import { formatCapabilityHistoryAxisTime } from "./capabilityHistoryFormat";
import { historyChartData, recordingReasonLabel, recordingReasonLabels } from "./historyChartData";
import TimeSeriesChart from "./TimeSeriesChart";
const EMPTY_POINTS: HistoryPoint[] = [];
export default function MiniChart({
  capability,
  range = "24h",
  onData,
}: {
  capability?: Capability;
  range?: string;
  onData?: (points: HistoryPoint[]) => void;
}) {
  const { data: points = EMPTY_POINTS } = useHistoryQuery(capability?.id, range);
  const reportData = useEffectEvent(() => onData?.(points));
  useEffect(() => reportData(), [points]);
  const data = historyChartData(points.slice(-400), range).map((p) => ({
    ...p,
    time: formatCapabilityHistoryAxisTime(p.timestamp, range),
  }));
  const continuity = points.filter((point) => point.recording_state === "missing" || point.recording_state === "reconstructed");
  const reasons = recordingReasonLabels(continuity);
  const series = useMemo(() => [
    {
      id: "recorded",
      label: "Recorded",
      color: "#3478f6",
      area: true,
      data: data.map((point) => ({
        id: `recorded-${point.timestamp}`,
        timestamp: new Date(point.timestamp),
        value: point.recorded_value,
        detail: point.recording_state === "missing"
          ? recordingReasonLabel(point.missing_reason)
          : point.recording_state === "reconstructed"
          ? point.recovered_change == null
            ? "Cumulative change recovered"
            : `${point.recovered_change.toFixed(2)}${capability?.unit ?? ""} recovered`
          : point.value == null
          ? "No value"
          : `${point.value.toFixed(1)}${capability?.unit ?? ""}`,
      })),
    },
    {
      id: "estimated",
      label: "Estimated",
      color: "var(--warning)",
      dashed: true,
      data: data.map((point) => ({ id: `estimated-${point.timestamp}`, timestamp: new Date(point.timestamp), value: point.estimated_value })),
    },
  ], [capability?.unit, data]);
  const formatX = useCallback((timestamp: Date) => formatCapabilityHistoryAxisTime(timestamp.toISOString(), range), [range]);
  const formatY = useCallback((value: number) => `${value.toFixed(1)}${capability?.unit ?? ""}`, [capability?.unit]);
  return (
    <div className="chart">
      <TimeSeriesChart ariaLabel={`${capability?.name ?? "Capability"} history`} ariaDescription="Recorded readings and reconstructed estimates over time." formatX={formatX} formatY={formatY} height={260} hideAxes series={series} />
      {continuity.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-x-3 gap-y-1 text-[9px] text-[var(--text-muted)]" aria-label="Recording continuity">
          {reasons.length > 0 && <span>Gap · {reasons.join(" · ")}</span>}
          {continuity.some((point) => point.recording_state === "reconstructed") && <span className="text-[var(--warning)]">Dashed marker · cumulative change recovered</span>}
        </div>
      )}
    </div>
  );
}
