import type { Capability, Device } from "../types";

export function sanitisingCapability(device: Device, kind: Capability["kind"]) {
  return device.capabilities.find((capability) => capability.kind === kind);
}

export function sanitisingNumber(device: Device, kind: Capability["kind"]) {
  const value = sanitisingCapability(device, kind)?.value;
  return typeof value === "number" ? value : null;
}

export function formatSanitisingDuration(seconds: number | null) {
  if (seconds == null || !Number.isFinite(seconds)) return "Unknown";
  if (seconds < 60) return `${Math.max(0, Math.round(seconds))} sec`;
  const hours = Math.floor(seconds / 3_600);
  const minutes = Math.floor((seconds % 3_600) / 60);
  return hours > 0 ? `${hours}h${minutes ? ` ${minutes}m` : ""}` : `${minutes} min`;
}

export const sanitisingDurationOptions = [3_600, 7_200, 14_400];
