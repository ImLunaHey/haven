import { useId } from "react";
import {
  Area,
  AreaChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { useHistoryQuery } from "../queries/useHistoryQuery";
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

const MAX_POINTS = 240;

export default function CapabilityHistoryChart({ capability, range = "24h" }: { capability: Capability; range?: string }) {
  const history = useHistoryQuery(capability.id, range);
  const gradientId = `capability-history-${useId().replaceAll(":", "")}`;
  const points = (history.data ?? []).slice(-MAX_POINTS);
  const values = points.map((point) => point.value);
  const latest = points.at(-1)?.value;
  const minimum = values.length > 0 ? Math.min(...values) : undefined;
  const maximum = values.length > 0 ? Math.max(...values) : undefined;
  const average = values.length > 0
    ? values.reduce((total, value) => total + value, 0) / values.length
    : undefined;
  const firstTimestamp = points.at(0)?.timestamp;
  const latestTimestamp = points.at(-1)?.timestamp;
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
          <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">{points.length} local {points.length === 1 ? "reading" : "readings"}</p>
        </div>
        <time className="shrink-0 text-right text-[9px] text-[var(--text-muted)]" dateTime={latestTimestamp}>
          Updated {latestTimestamp ? formatCapabilityHistoryAxisTime(latestTimestamp) : "—"}
        </time>
      </div>
      <div
        aria-label={`${capability.name} history chart for the last ${capabilityHistoryRangeDescription(range)}`}
        className="h-72 min-w-0 max-w-full overflow-hidden rounded-md bg-[var(--surface-muted)]/35 pt-2 max-sm:h-64"
        role="img"
      >
        <span className="sr-only">Vertical axis: {axisLabel}</span>
        <span className="sr-only">Horizontal axis: Time</span>
        <ResponsiveContainer width="100%" height="100%" minWidth={0}>
          <AreaChart data={points} margin={{ top: 8, right: 10, bottom: 8, left: 8 }}>
            <defs>
              <linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor="var(--accent)" stopOpacity={0.24} />
                <stop offset="100%" stopColor="var(--accent)" stopOpacity={0.01} />
              </linearGradient>
            </defs>
            <CartesianGrid stroke="var(--separator)" strokeDasharray="3 5" vertical={false} />
            <XAxis
              axisLine={false}
              dataKey="timestamp"
              height={42}
              label={{
                value: "Time",
                position: "insideBottom",
                offset: -2,
                fill: "var(--text-muted)",
                fontSize: 9,
              }}
              minTickGap={30}
              tick={{ fill: "var(--text-muted)", fontSize: 9 }}
              tickFormatter={(timestamp) => formatCapabilityHistoryAxisTime(timestamp, range)}
              tickLine={false}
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
            <Tooltip
              allowEscapeViewBox={{ x: false, y: false }}
              contentStyle={{
                background: "var(--surface-elevated)",
                border: "1px solid var(--separator)",
                borderRadius: 10,
                boxShadow: "0 12px 32px rgb(0 0 0 / 0.14)",
                color: "var(--text)",
                fontSize: 11,
              }}
              formatter={(value) => [formatCapabilityHistoryValue(Number(value), capability.unit), capability.name]}
              labelFormatter={(label) => formatCapabilityHistoryTooltipTime(String(label))}
            />
            <Area
              dataKey="value"
              activeDot={{ fill: "var(--surface)", r: 4, stroke: "var(--accent)", strokeWidth: 2 }}
              connectNulls
              dot={points.length < 12 ? { fill: "var(--surface)", r: 2.5, strokeWidth: 2 } : false}
              fill={`url(#${gradientId})`}
              isAnimationActive={false}
              stroke="var(--accent)"
              strokeWidth={2.25}
              type="monotone"
            />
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
