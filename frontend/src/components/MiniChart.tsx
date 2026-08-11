import { useEffect } from "react";
import { Area, AreaChart, ResponsiveContainer, Tooltip } from "recharts";
import type { Capability, HistoryPoint } from "../types";
import { useHistoryQuery } from "../queries/useHistoryQuery";
import { formatCapabilityHistoryAxisTime } from "./capabilityHistoryFormat";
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
  useEffect(() => onData?.(points), [points, onData]);
  const data = points.slice(-400).map((p) => ({
    time: formatCapabilityHistoryAxisTime(p.timestamp, range),
    value: p.value,
  }));
  return (
    <div className="chart">
      <ResponsiveContainer>
        <AreaChart data={data}>
          <defs>
            <linearGradient id="blue">
              <stop stopColor="#3478f6" stopOpacity=".28" />
              <stop offset="1" stopColor="#3478f6" stopOpacity="0" />
            </linearGradient>
          </defs>
          <Area
            type="monotone"
            dataKey="value"
            stroke="#3478f6"
            strokeWidth={2.4}
            fill="url(#blue)"
          />
          <Tooltip
            formatter={(value) => [
              `${Number(value).toFixed(1)}${capability?.unit ?? ""}`,
              capability?.name ?? "Value",
            ]}
            contentStyle={{ border: 0, borderRadius: 12 }}
          />
        </AreaChart>
      </ResponsiveContainer>
    </div>
  );
}
