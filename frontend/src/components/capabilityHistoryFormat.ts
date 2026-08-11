export function formatCapabilityHistoryAxisTime(timestamp: string) {
  return new Date(timestamp).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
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
