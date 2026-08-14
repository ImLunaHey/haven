import { describe, expect, it } from "vitest";
import type { HistoryPoint } from "../types";
import { historyChartData } from "./historyChartData";

function point(timestamp: string, value: number): HistoryPoint {
  return { capability_id: "temperature", timestamp, value, recording_state: "recorded", missing_reason: null, recovered_change: null };
}

describe("historyChartData", () => {
  it("keeps readings connected when they follow the normal cadence", () => {
    const points = [
      point("2026-08-11T20:00:00Z", 24.1),
      point("2026-08-11T20:10:00Z", 24.2),
      point("2026-08-11T20:20:00Z", 24.3),
      point("2026-08-11T20:30:00Z", 24.4),
    ];

    expect(historyChartData(points, "24h").map(({ timestamp_ms: _timestamp, recorded_value: _recorded, estimated_value: _estimated, reconstructed_change: _reconstructed, ...item }) => item)).toEqual(points);
  });

  it("inserts a null point across an overnight telemetry gap", () => {
    const points = [
      point("2026-08-11T20:00:00Z", 24.1),
      point("2026-08-11T20:10:00Z", 24.2),
      point("2026-08-12T09:30:00Z", 24.8),
    ];

    const chart = historyChartData(points, "24h");

    expect(chart).toHaveLength(4);
    expect(chart[2]).toMatchObject({ value: null, timestamp: "2026-08-12T02:50:00.000Z" });
  });

  it("keeps change-driven readings continuous between reports", () => {
    const points = [
      point("2026-08-11T20:00:00Z", 3),
      point("2026-08-11T20:10:00Z", 4),
      point("2026-08-12T09:30:00Z", 8),
    ];

    expect(historyChartData(points, "24h", true)).toHaveLength(3);
  });

  it("uses the selected range aggregation cadence as a minimum threshold", () => {
    const points = [
      point("2026-08-01T10:00:00Z", 24.1),
      point("2026-08-01T10:30:00Z", 24.2),
      point("2026-08-01T12:30:00Z", 24.8),
    ];

    expect(historyChartData(points, "7d")).toHaveLength(4);
    expect(historyChartData(points, "30d").map(({ timestamp_ms: _timestamp, recorded_value: _recorded, estimated_value: _estimated, reconstructed_change: _reconstructed, ...item }) => item)).toEqual(points);
  });

  it("retains elapsed time so overnight gaps take their proportional chart width", () => {
    const chart = historyChartData([
      point("2026-08-11T23:50:00Z", 24.1),
      {
        ...point("2026-08-12T04:15:00Z", 0),
        value: null,
        recording_state: "missing",
        missing_reason: "haven_offline",
      },
      point("2026-08-12T08:40:00Z", 24.8),
    ], "24h");

    expect(chart.map((item) => item.timestamp_ms)).toEqual([
      Date.parse("2026-08-11T23:50:00Z"),
      Date.parse("2026-08-12T04:15:00Z"),
      Date.parse("2026-08-12T08:40:00Z"),
    ]);
    expect(chart[2].timestamp_ms - chart[0].timestamp_ms).toBe(8 * 60 * 60 * 1_000 + 50 * 60 * 1_000);
  });

  it("keeps an exact cumulative recovery as a marker without inventing a curve", () => {
    const points = [
      point("2026-08-11T20:00:00Z", 10),
      { ...point("2026-08-11T21:00:00Z", 10.6), timestamp: "2026-08-11T20:30:00Z", value: null, recording_state: "reconstructed" as const, missing_reason: "haven_offline" as const, recovered_change: 0.6 },
      point("2026-08-11T21:00:00Z", 10.6),
    ];

    const chart = historyChartData(points, "24h");

    expect(chart.map((item) => item.reconstructed_change)).toEqual([null, 0.6, null]);
    expect(chart.map((item) => item.recorded_value)).toEqual([10, null, 10.6]);
    expect(chart[1].recorded_value).toBeNull();
  });
});
