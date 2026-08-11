export function formatCapabilityHistoryAxisTime(timestamp: string, range = "24h") {
  const date = new Date(timestamp);
  if (range === "12m") return date.toLocaleDateString([], { month: "short" });
  if (range === "30d") return date.toLocaleDateString([], { day: "numeric", month: "short" });
  if (range === "7d") return date.toLocaleDateString([], { weekday: "short", hour: "2-digit" });
  return date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}

export function capabilityHistoryRangeLabel(range: string) {
  return ({ "24h": "24 hour", "7d": "7 day", "30d": "30 day", "12m": "12 month" } as Record<string, string>)[range] ?? range;
}

export function capabilityHistoryRangeDescription(range: string) {
  return ({ "24h": "24 hours", "7d": "7 days", "30d": "30 days", "12m": "12 months" } as Record<string, string>)[range] ?? range;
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
  return new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 }).format(value);
}

export function formatCapabilityHistoryValue(value: number, unit?: string | null) {
  const maximumFractionDigits = Math.abs(value) > 0 && Math.abs(value) < 1 ? 3 : 2;
  return `${new Intl.NumberFormat(undefined, { maximumFractionDigits }).format(value)}${unit ?? ""}`;
}
