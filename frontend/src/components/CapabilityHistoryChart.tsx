import { useId } from "react";
import {
  Area,
  AreaChart,
  CartesianGrid,
  ResponsiveContainer,
  ReferenceLine,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { useHistoryQuery } from "../queries/useHistoryQuery";
import type { Capability } from "../types";
import CapabilityHistoryMessage from "./CapabilityHistoryMessage";
import CapabilityHistoryStatistic from "./CapabilityHistoryStatistic";
import ChartTooltip from "./ChartTooltip";
import {
  formatCapabilityHistoryAxisNumber,
  formatCapabilityHistoryAxisTime,
  formatCapabilityHistoryTooltipTime,
  formatCapabilityHistoryValue,
  capabilityHistoryRangeDescription,
  capabilityHistoryRangeLabel,
} from "./capabilityHistoryFormat";
import { historyChartData, recordingReasonLabel, recordingReasonLabels } from "./historyChartData";

const MAX_POINTS = 400;

export default function CapabilityHistoryChart({ capability, range = "24h" }: { capability: Capability; range?: string }) {
  const history = useHistoryQuery(capability.id, range);
  const gradientId = `capability-history-${useId().replaceAll(":", "")}`;
  const points = (history.data ?? []).slice(-MAX_POINTS);
  const chartPoints = historyChartData(points, range);
  const recordedPoints = points.filter((point) => point.recording_state === "recorded" && point.value != null);
  const continuityPoints = points.filter((point) => point.recording_state === "missing" || point.recording_state === "reconstructed");
  const missingReasons = recordingReasonLabels(continuityPoints);
  const values = recordedPoints.map((point) => point.value as number);
  const latest = recordedPoints.at(-1)?.value ?? undefined;
  const minimum = values.length > 0 ? Math.min(...values) : undefined;
  const maximum = values.length > 0 ? Math.max(...values) : undefined;
  const average = values.length > 0
    ? values.reduce((total, value) => total + value, 0) / values.length
    : undefined;
  const firstTimestamp = recordedPoints.at(0)?.timestamp;
  const latestTimestamp = recordedPoints.at(-1)?.timestamp;
  const axisLabel = capability.unit
    ? `${capability.name} (${capability.unit})`
    : capability.name;

  if (history.isPending) {
    return <CapabilityHistoryMessage message={`Loading ${capability.name.toLowerCase()} history…`} />;
  }

  if (history.isError) {
    return <CapabilityHistoryMessage message="History will return when the backend reconnects." />;
  }

  if (points.length === 0) {
    return <CapabilityHistoryMessage message="Collecting the first readings for this device." />;
  }

  return (
    <div className="grid min-w-0 max-w-full gap-3">
      <dl className="grid grid-cols-2 gap-y-3 rounded-lg bg-[var(--surface-muted)] py-2.5 sm:grid-cols-4 sm:divide-x sm:divide-[var(--separator)]">
        <CapabilityHistoryStatistic label="Current" value={latest} unit={capability.unit} />
        <CapabilityHistoryStatistic label="Average" value={average} unit={capability.unit} />
        <CapabilityHistoryStatistic label="Minimum" value={minimum} unit={capability.unit} />
        <CapabilityHistoryStatistic label="Maximum" value={maximum} unit={capability.unit} />
      </dl>
      <div className="flex min-w-0 items-end justify-between gap-3">
        <div className="min-w-0">
          <h4 className="m-0 truncate text-[11px] font-semibold capitalize">{capability.name} trend</h4>
          <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">{recordedPoints.length} local {recordedPoints.length === 1 ? "reading" : "readings"}</p>
        </div>
        <time className="shrink-0 text-right text-[9px] text-[var(--text-muted)]" dateTime={latestTimestamp}>
          Updated {latestTimestamp ? formatCapabilityHistoryAxisTime(latestTimestamp) : "—"}
        </time>
      </div>
      {continuityPoints.length > 0 && (
        <div className="flex flex-wrap gap-3 text-[9px] text-[var(--text-muted)]" aria-label="Recording continuity">
          {missingReasons.length > 0 && <span>Gap · {missingReasons.join(" · ")}</span>}
          {continuityPoints.some((point) => point.recording_state === "reconstructed") && <span className="text-[var(--warning)]">Dashed marker · exact cumulative change recovered</span>}
        </div>
      )}
      <div
        aria-label={`${capability.name} history chart for ${capabilityHistoryRangeDescription(range)}`}
        className="h-72 min-w-0 max-w-full overflow-hidden rounded-md bg-[var(--surface-muted)]/35 pt-2 max-sm:h-64"
        role="img"
      >
        <span className="sr-only">Vertical axis: {axisLabel}</span>
        <span className="sr-only">Horizontal axis: Time</span>
        <ResponsiveContainer width="100%" height="100%" minWidth={0}>
          <AreaChart data={chartPoints} margin={{ top: 8, right: 10, bottom: 8, left: 8 }}>
            <defs>
              <linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor="var(--accent)" stopOpacity={0.24} />
                <stop offset="100%" stopColor="var(--accent)" stopOpacity={0.01} />
              </linearGradient>
            </defs>
            <CartesianGrid stroke="var(--separator)" strokeDasharray="3 5" vertical={false} />
            <XAxis
              axisLine={false}
              dataKey="timestamp_ms"
              domain={["dataMin", "dataMax"]}
              height={42}
              label={{
                value: "Time",
                position: "insideBottom",
                offset: -2,
                fill: "var(--text-muted)",
                fontSize: 9,
              }}
              minTickGap={30}
              scale="time"
              tick={{ fill: "var(--text-muted)", fontSize: 9 }}
              tickFormatter={(timestamp) => formatCapabilityHistoryAxisTime(new Date(Number(timestamp)).toISOString(), range)}
              tickLine={false}
              type="number"
            />
            <YAxis
              axisLine={false}
              domain={["auto", "auto"]}
              label={{
                value: axisLabel,
                angle: -90,
                position: "insideLeft",
                fill: "var(--text-muted)",
                fontSize: 9,
              }}
              tick={{ fill: "var(--text-muted)", fontSize: 9 }}
              tickFormatter={formatCapabilityHistoryAxisNumber}
              tickLine={false}
              width={58}
            />
            <Tooltip allowEscapeViewBox={{ x: false, y: false }} content={({ active, label }) => {
              if (!active || label == null) return null;
              const point = chartPoints.find((candidate) => candidate.timestamp_ms === Number(label));
              if (!point) return null;
              const detail = point.recording_state === "missing"
                ? recordingReasonLabel(point.missing_reason)
                : point.recording_state === "reconstructed"
                ? `${point.recovered_change == null ? "Cumulative change recovered" : `${formatCapabilityHistoryValue(point.recovered_change, capability.unit)} recovered`} · ${recordingReasonLabel(point.missing_reason)}`
                : point.value == null
                ? "No value"
                : formatCapabilityHistoryValue(point.value, capability.unit);
              return (
                <ChartTooltip
                  detail={detail}
                  footer={formatCapabilityHistoryTooltipTime(point.timestamp)}
                  title={point.recording_state.replaceAll("_", " ").replace(/^./, (character) => character.toUpperCase())}
                />
              );
            }} />
            <Area
              connectNulls={false}
              dataKey="recorded_value"
              activeDot={{ fill: "var(--surface)", r: 4, stroke: "var(--accent)", strokeWidth: 2 }}
              dot={points.length < 12 ? { fill: "var(--surface)", r: 2.5, strokeWidth: 2 } : false}
              fill={`url(#${gradientId})`}
              isAnimationActive={false}
              stroke="var(--accent)"
              strokeWidth={2.25}
              type="monotone"
            />
            <Area connectNulls={false} dataKey="estimated_value" dot={false} fill="none" isAnimationActive={false} name="Estimated" stroke="var(--warning)" strokeDasharray="3 3" strokeWidth={2.25} type="linear" />
            {chartPoints.filter((point) => point.recording_state === "reconstructed").map((point) => (
              <ReferenceLine key={point.timestamp} stroke="var(--warning)" strokeDasharray="6 4" strokeWidth={1.5} x={point.timestamp_ms} />
            ))}
          </AreaChart>
        </ResponsiveContainer>
      </div>
      <div className="flex min-w-0 justify-between gap-3 text-[8px] text-[var(--text-muted)]">
        <time className="truncate" dateTime={firstTimestamp}>{firstTimestamp ? formatCapabilityHistoryTooltipTime(firstTimestamp) : "—"}</time>
        <span className="shrink-0">{capabilityHistoryRangeLabel(range)} history</span>
        <time className="truncate text-right" dateTime={latestTimestamp}>{latestTimestamp ? formatCapabilityHistoryTooltipTime(latestTimestamp) : "—"}</time>
      </div>
    </div>
  );
}
