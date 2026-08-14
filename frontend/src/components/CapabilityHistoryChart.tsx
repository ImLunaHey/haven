import { useCallback, useMemo } from "react";
import { useSuspenseHistoryQuery } from "../queries/useHistoryQuery";
import type { Capability } from "../types";
import CapabilityHistoryMessage from "./CapabilityHistoryMessage";
import CapabilityHistoryStatistic from "./CapabilityHistoryStatistic";
import {
  formatCapabilityHistoryAxisNumber,
  formatCapabilityHistoryAxisTime,
  formatCapabilityHistoryTooltipTime,
  formatCapabilityHistoryValue,
  capabilityHistoryRangeDescription,
  capabilityHistoryRangeLabel,
} from "./capabilityHistoryFormat";
import { capabilityHistoryHoldsLastValue, historyChartData, recordingReasonLabel, recordingReasonLabels } from "./historyChartData";
import HistoryQueryBoundary from "./HistoryQueryBoundary";
import TimeSeriesChart from "./TimeSeriesChart";

const MAX_POINTS = 400;

export default function CapabilityHistoryChart({ capability, range = "24h" }: { capability: Capability; range?: string }) {
  return (
    <HistoryQueryBoundary
      capabilityId={capability.id}
      loadingMessage={`Loading ${capability.name.toLowerCase()} history…`}
      range={range}
    >
      <CapabilityHistoryContent capability={capability} range={range} />
    </HistoryQueryBoundary>
  );
}

function CapabilityHistoryContent({ capability, range }: { capability: Capability; range: string }) {
  const { data } = useSuspenseHistoryQuery(capability.id, range);
  const points = useMemo(() => data.slice(-MAX_POINTS), [data]);
  const holdsLastValue = capabilityHistoryHoldsLastValue(capability.kind);
  const chartPoints = useMemo(() => historyChartData(points, range, holdsLastValue), [holdsLastValue, points, range]);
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
  const series = useMemo(() => [
    {
      id: "recorded",
      label: "Recorded",
      color: "var(--accent)",
      area: true,
      areaBaseline: "data-min" as const,
      curve: holdsLastValue ? "step-after" as const : undefined,
      points: points.length < 12,
      data: chartPoints.map((point) => ({
        id: `recorded-${point.timestamp}`,
        timestamp: new Date(point.timestamp),
        value: point.recorded_value,
        detail: point.recording_state === "missing"
          ? recordingReasonLabel(point.missing_reason)
          : point.recording_state === "reconstructed"
          ? `${point.recovered_change == null ? "Cumulative change recovered" : `${formatCapabilityHistoryValue(point.recovered_change, capability.unit)} recovered`} · ${recordingReasonLabel(point.missing_reason)}`
          : point.value == null
          ? "No value"
          : formatCapabilityHistoryValue(point.value, capability.unit),
      })),
    },
    {
      id: "estimated",
      label: "Estimated",
      color: "var(--warning)",
      dashed: true,
      data: chartPoints.map((point) => ({ id: `estimated-${point.timestamp}`, timestamp: new Date(point.timestamp), value: point.estimated_value })),
    },
  ], [capability.unit, chartPoints, holdsLastValue, points.length]);
  const formatX = useCallback((timestamp: Date) => formatCapabilityHistoryAxisTime(timestamp.toISOString(), range), [range]);
  const formatY = useCallback((value: number) => formatCapabilityHistoryAxisNumber(value), []);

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
        className="h-72 min-w-0 max-w-full overflow-hidden rounded-md bg-[var(--surface-muted)]/35 p-1"
      >
        <span className="sr-only">Vertical axis: {axisLabel}</span>
        <span className="sr-only">Horizontal axis: Time</span>
        <TimeSeriesChart ariaLabel={`${capability.name} history chart for ${capabilityHistoryRangeDescription(range)}`} ariaDescription={`Vertical axis: ${axisLabel}. Horizontal axis: time.`} formatX={formatX} formatY={formatY} height={280} series={series} xLabel="Time" yLabel={axisLabel} />
      </div>
      <div className="flex min-w-0 justify-between gap-3 text-[8px] text-[var(--text-muted)]">
        <time className="truncate" dateTime={firstTimestamp}>{firstTimestamp ? formatCapabilityHistoryTooltipTime(firstTimestamp) : "—"}</time>
        <span className="shrink-0">{capabilityHistoryRangeLabel(range)} history</span>
        <time className="truncate text-right" dateTime={latestTimestamp}>{latestTimestamp ? formatCapabilityHistoryTooltipTime(latestTimestamp) : "—"}</time>
      </div>
    </div>
  );
}
