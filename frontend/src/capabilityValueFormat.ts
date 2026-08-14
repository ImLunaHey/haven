import type { Capability } from "./types";

function decimal(value: number) {
  return value.toLocaleString([], { maximumFractionDigits: 1, minimumFractionDigits: 0 });
}

function durationParts(totalSeconds: number) {
  const sign = totalSeconds < 0 ? "−" : "";
  const absolute = Math.abs(totalSeconds);
  if (absolute < 1) return `${sign}${decimal(absolute * 1_000)}ms`;
  if (absolute < 60) return `${sign}${decimal(absolute)}s`;

  const rounded = Math.round(absolute);
  const days = Math.floor(rounded / 86_400);
  const hours = Math.floor((rounded % 86_400) / 3_600);
  const minutes = Math.floor((rounded % 3_600) / 60);
  const seconds = rounded % 60;
  if (days > 0) return `${sign}${days}d${hours > 0 ? ` ${hours}hr` : ""}`;
  if (hours > 0) return `${sign}${hours}hr${minutes > 0 ? ` ${minutes}m` : ""}`;
  return `${sign}${minutes}m${seconds > 0 ? ` ${seconds}s` : ""}`;
}

export function formatCapabilityNumber(value: number, unit?: string | null) {
  if (unit === "ms") return durationParts(value / 1_000);
  if (unit === "s") return durationParts(value);
  return `${value.toFixed(1)}${unit ?? ""}`;
}

export function formatCapabilityValue(capability: Capability) {
  return typeof capability.value === "number"
    ? formatCapabilityNumber(capability.value, capability.unit)
    : `${capability.value}${capability.unit ?? ""}`;
}
