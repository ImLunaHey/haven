import { useEffect } from "react";
import { useQuery } from "@tanstack/react-query";
import { Area, AreaChart, ResponsiveContainer, Tooltip } from "recharts";
import { api } from "../api";
import type { Capability, HistoryPoint } from "../types";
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
  const { data: points = EMPTY_POINTS } = useQuery({
    queryKey: ["history", capability?.id, range],
    queryFn: () => api.history(capability!.id, range),
    enabled: Boolean(capability),
    staleTime: 3000,
    refetchInterval: 8000,
  });
  useEffect(() => onData?.(points), [points, onData]);
  const data = points.slice(-180).map((p) => ({
    time: new Date(p.timestamp).toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
    }),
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
