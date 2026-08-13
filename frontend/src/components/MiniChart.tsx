import { useEffect, useId } from "react";
import { Area, AreaChart, ReferenceLine, ResponsiveContainer, Tooltip, XAxis } from "recharts";
import type { Capability, HistoryPoint } from "../types";
import { useHistoryQuery } from "../queries/useHistoryQuery";
import { formatCapabilityHistoryAxisTime } from "./capabilityHistoryFormat";
import ChartTooltip from "./ChartTooltip";
import { historyChartData, recordingReasonLabel, recordingReasonLabels } from "./historyChartData";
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
  const gradientId = `mini-chart-${useId().replaceAll(":", "")}`;
  useEffect(() => onData?.(points), [points, onData]);
  const data = historyChartData(points.slice(-400), range).map((p) => ({
    ...p,
    time: formatCapabilityHistoryAxisTime(p.timestamp, range),
  }));
  const continuity = points.filter((point) => point.recording_state === "missing" || point.recording_state === "reconstructed");
  const reasons = recordingReasonLabels(continuity);
  return (
    <div className="chart">
      <ResponsiveContainer>
        <AreaChart data={data}>
          <defs>
            <linearGradient id={gradientId}>
              <stop stopColor="#3478f6" stopOpacity=".28" />
              <stop offset="1" stopColor="#3478f6" stopOpacity="0" />
            </linearGradient>
          </defs>
          <XAxis dataKey="timestamp_ms" domain={["dataMin", "dataMax"]} hide scale="time" type="number" />
          <Area
            connectNulls={false}
            type="monotone"
            dataKey="recorded_value"
            stroke="#3478f6"
            strokeWidth={2.4}
            fill={`url(#${gradientId})`}
          />
          <Area connectNulls={false} dataKey="estimated_value" fill="none" stroke="var(--warning)" strokeDasharray="3 3" strokeWidth={2.4} type="linear" />
          {data.filter((point) => point.recording_state === "reconstructed").map((point) => (
            <ReferenceLine key={point.timestamp} stroke="var(--warning)" strokeDasharray="6 4" strokeWidth={1.5} x={point.timestamp_ms} />
          ))}
          <Tooltip
            content={({ active, payload }) => {
              if (!active) return null;
              const point = payload?.[0]?.payload as (typeof data)[number] | undefined;
              if (!point) return null;
              const detail = point.recording_state === "missing"
                ? recordingReasonLabel(point.missing_reason)
                : point.recording_state === "reconstructed"
                ? point.recovered_change == null
                  ? "Cumulative change recovered"
                  : `${point.recovered_change.toFixed(2)}${capability?.unit ?? ""} recovered`
                : point.value == null
                ? "No value"
                : `${point.value.toFixed(1)}${capability?.unit ?? ""}`;
              return (
                <ChartTooltip
                  detail={detail}
                  footer={point.time}
                  title={point.recording_state.replaceAll("_", " ").replace(/^./, (character) => character.toUpperCase())}
                />
              );
            }}
          />
        </AreaChart>
      </ResponsiveContainer>
      {continuity.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-x-3 gap-y-1 text-[9px] text-[var(--text-muted)]" aria-label="Recording continuity">
          {reasons.length > 0 && <span>Gap · {reasons.join(" · ")}</span>}
          {continuity.some((point) => point.recording_state === "reconstructed") && <span className="text-[var(--warning)]">Dashed marker · cumulative change recovered</span>}
        </div>
      )}
    </div>
  );
}
