export function formatDataRate(bitsPerSecond: number): string {
  if (!Number.isFinite(bitsPerSecond) || bitsPerSecond <= 0) return "0 bps";
  if (bitsPerSecond < 1_000) return `${Math.round(bitsPerSecond)} bps`;
  if (bitsPerSecond < 1_000_000)
    return `${(bitsPerSecond / 1_000).toFixed(bitsPerSecond < 10_000 ? 1 : 0)} Kbps`;
  if (bitsPerSecond < 1_000_000_000)
    return `${(bitsPerSecond / 1_000_000).toFixed(bitsPerSecond < 10_000_000 ? 1 : 0)} Mbps`;
  return `${(bitsPerSecond / 1_000_000_000).toFixed(1)} Gbps`;
}

export function formatUptime(seconds?: number | null): string {
  if (!seconds || seconds < 0) return "Just connected";
  const days = Math.floor(seconds / 86_400);
  const hours = Math.floor((seconds % 86_400) / 3_600);
  if (days > 0) return `${days}d ${hours}h`;
  const minutes = Math.floor((seconds % 3_600) / 60);
  if (hours > 0) return `${hours}h ${minutes}m`;
  return `${Math.max(1, minutes)}m`;
}

export function formatNetworkKind(kind: string): string {
  return kind
    .split("_")
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join(" ");
}

export function formatPortSpeed(speedMbps?: number | null): string {
  if (!speedMbps || speedMbps <= 0) return "—";
  if (speedMbps >= 1_000) {
    const gigabits = speedMbps / 1_000;
    return `${Number.isInteger(gigabits) ? gigabits : gigabits.toFixed(1)}G`;
  }
  return `${speedMbps}M`;
}
