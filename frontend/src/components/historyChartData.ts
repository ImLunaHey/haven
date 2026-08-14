import type { Capability, HistoryPoint } from "../types";

export type HistoryChartPoint = Omit<HistoryPoint, "value"> & {
  value: number | null;
  timestamp_ms: number;
  recorded_value: number | null;
  estimated_value: number | null;
  reconstructed_change: number | null;
};

const MINIMUM_GAP_MS: Record<string, number> = {
  "24h": 15 * 60 * 1_000,
  "7d": 90 * 60 * 1_000,
  "30d": 6 * 60 * 60 * 1_000,
  "12m": 3 * 24 * 60 * 60 * 1_000,
  lifetime: 15 * 60 * 1_000,
};

export function capabilityHistoryHoldsLastValue(kind: Capability["kind"]) {
  return kind === "battery" || kind === "illuminance";
}

export function historyChartData(points: HistoryPoint[], range: string, holdsLastValue = false): HistoryChartPoint[] {
  const expanded = hasExplicitContinuity(points) || holdsLastValue ? points : insertLegacyGaps(points, range);
  return expanded.map((point) => {
    return {
      ...point,
      timestamp_ms: Date.parse(point.timestamp),
      recorded_value: point.recording_state === "recorded" ? point.value : null,
      estimated_value: point.recording_state === "estimated" ? point.value : null,
      reconstructed_change: point.recording_state === "reconstructed"
        ? point.recovered_change
        : null,
    };
  });
}

function hasExplicitContinuity(points: HistoryPoint[]) {
  return points.some((point) => point.recording_state === "missing" || point.recording_state === "reconstructed");
}

function insertLegacyGaps(points: HistoryPoint[], range: string): HistoryPoint[] {
  if (points.length < 3) return points;

  const timestamps = points.map((point) => Date.parse(point.timestamp));
  const intervals = timestamps
    .slice(1)
    .map((timestamp, index) => timestamp - timestamps[index])
    .filter((interval) => Number.isFinite(interval) && interval > 0)
    .sort((left, right) => left - right);
  if (intervals.length < 2) return points;

  const typicalInterval = intervals[Math.floor((intervals.length - 1) / 2)];
  const gapThreshold = Math.max(MINIMUM_GAP_MS[range] ?? MINIMUM_GAP_MS["24h"], typicalInterval * 3);
  const result: HistoryPoint[] = [];

  points.forEach((point, index) => {
    if (index > 0) {
      const previousTimestamp = timestamps[index - 1];
      const timestamp = timestamps[index];
      if (Number.isFinite(previousTimestamp) && Number.isFinite(timestamp) && timestamp - previousTimestamp > gapThreshold) {
        result.push({
          capability_id: point.capability_id,
          timestamp: new Date(previousTimestamp + (timestamp - previousTimestamp) / 2).toISOString(),
          value: null,
          recording_state: "missing",
          missing_reason: "unknown",
          recovered_change: null,
        });
      }
    }
    result.push(point);
  });

  return result;
}

export function recordingReasonLabel(reason: HistoryPoint["missing_reason"]) {
  if (reason === "haven_offline") return "Haven was offline";
  if (reason === "device_unavailable") return "Device was unavailable";
  if (reason === "source_unavailable") return "Recording source was unavailable";
  if (reason === "database_unavailable") return "Recording database was unavailable";
  return "No recording was received";
}

export function recordingReasonLabels(points: HistoryPoint[]) {
  return [...new Set(
    points
      .filter((point) => point.recording_state === "missing" || point.recording_state === "reconstructed")
      .map((point) => recordingReasonLabel(point.missing_reason)),
  )];
}
