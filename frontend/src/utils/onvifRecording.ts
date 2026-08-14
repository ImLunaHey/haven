import type { OnvifRecordingStatus, OnvifRecordingTrackType } from "../types";

const recordingDateFormatter = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

export function recordingStatusLabel(status: OnvifRecordingStatus | null): string {
  if (!status) return "Available";
  return {
    initiated: "Starting",
    recording: "Recording",
    stopped: "Retained",
    removing: "Removing",
    removed: "Removed",
    unknown: "Available",
  }[status];
}

export function recordingTrackLabel(kind: OnvifRecordingTrackType | null): string {
  if (!kind || kind === "unknown") return "Track";
  return kind[0].toUpperCase() + kind.slice(1);
}

export function recordingDate(value: string | null): string | null {
  if (!value) return null;
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return null;
  return recordingDateFormatter.format(date);
}

export function recordingRetention(value: string | null): string | null {
  if (!value) return null;
  const match = /^P(?:(\d+)D)?(?:T(?:(\d+)H)?(?:(\d+)M)?(?:(\d+(?:\.\d+)?)S)?)?$/.exec(value);
  if (!match) return value;
  const parts = [[match[1], "day"], [match[2], "hour"], [match[3], "minute"]] as const;
  const labels = parts.flatMap(([amount, unit]) => amount && Number(amount) > 0 ? [`${amount} ${unit}${amount === "1" ? "" : "s"}`] : []);
  if (labels.length === 0 && Number(match[4] ?? 0) === 0) return "Unlimited";
  if (match[4] && Number(match[4]) > 0) labels.push(`${match[4]} second${match[4] === "1" ? "" : "s"}`);
  return labels.join(" ");
}
