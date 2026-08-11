export const HISTORY_RANGES = [
  { value: "24h", shortLabel: "24H", label: "24 hours" },
  { value: "7d", shortLabel: "7D", label: "7 days" },
  { value: "30d", shortLabel: "30D", label: "30 days" },
  { value: "12m", shortLabel: "12M", label: "12 months" },
  { value: "lifetime", shortLabel: "ALL", label: "Lifetime" },
] as const;

export type HistoryRange = (typeof HISTORY_RANGES)[number]["value"];

export function isLifetimeHistoryRange(range: string): range is "lifetime" {
  return range === "lifetime";
}
