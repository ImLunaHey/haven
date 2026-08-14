import { isLifetimeHistoryRange } from "../historyRanges";

const oneDecimalFormatter = new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 });
const twoDecimalFormatter = new Intl.NumberFormat(undefined, { maximumFractionDigits: 2 });
const threeDecimalFormatter = new Intl.NumberFormat(undefined, { maximumFractionDigits: 3 });

export function formatCapabilityHistoryAxisTime(timestamp: string, range = "24h") {
  const date = new Date(timestamp);
  if (isLifetimeHistoryRange(range)) return date.toLocaleDateString([], { month: "short", year: "2-digit" });
  if (range === "12m") return date.toLocaleDateString([], { month: "short" });
  if (range === "30d") return date.toLocaleDateString([], { day: "numeric", month: "short" });
  if (range === "7d") return date.toLocaleDateString([], { weekday: "short", hour: "2-digit" });
  return date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}

export function capabilityHistoryRangeLabel(range: string) {
  return ({ "24h": "24 hour", "7d": "7 day", "30d": "30 day", "12m": "12 month", lifetime: "Lifetime" } as Record<string, string>)[range] ?? range;
}

export function capabilityHistoryRangeDescription(range: string) {
  return ({ "24h": "the last 24 hours", "7d": "the last 7 days", "30d": "the last 30 days", "12m": "the last 12 months", lifetime: "all recorded history" } as Record<string, string>)[range] ?? range;
}

export function formatCapabilityHistoryTooltipTime(timestamp: string) {
  return new Date(timestamp).toLocaleString([], {
    day: "numeric",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function formatCapabilityHistoryAxisNumber(value: number) {
  return oneDecimalFormatter.format(value);
}

export function formatCapabilityHistoryValue(value: number, unit?: string | null) {
  const maximumFractionDigits = Math.abs(value) > 0 && Math.abs(value) < 1 ? 3 : 2;
  const formatter = maximumFractionDigits === 3 ? threeDecimalFormatter : twoDecimalFormatter;
  return `${formatter.format(value)}${unit ?? ""}`;
}
