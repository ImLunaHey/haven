import type { Capability, Device } from "../types";

export function upsCapability(device: Device, kind: Capability["kind"]) {
  return device.capabilities.find((capability) => capability.kind === kind);
}

export function upsNumber(device: Device, kind: Capability["kind"]) {
  const value = upsCapability(device, kind)?.value;
  return typeof value === "number" ? value : null;
}

export function upsNumberNamed(device: Device, name: string) {
  const value = device.capabilities.find((capability) => capability.name.toLowerCase() === name.toLowerCase())?.value;
  return typeof value === "number" ? value : null;
}

export function formatUpsRuntime(seconds: number | null) {
  if (seconds == null) return "Unknown";
  if (seconds < 60) return `${Math.round(seconds)}s`;
  const minutes = Math.round(seconds / 60);
  return minutes < 60 ? `${minutes}m` : `${Math.floor(minutes / 60)}h ${minutes % 60}m`;
}

export function upsCommandLabel(command: string) {
  const known: Record<string, string> = {
    "beeper.toggle": "Toggle beeper",
    "beeper.enable": "Enable beeper",
    "beeper.disable": "Disable beeper",
    "beeper.mute": "Mute beeper",
    "test.battery.start.quick": "Quick battery test",
    "test.battery.start.deep": "Deep battery test",
    "test.battery.stop": "Stop battery test",
    "load.on": "Turn load on",
    "load.off": "Turn load off",
    "load.cycle": "Cycle load",
    "shutdown.return": "Shutdown and return",
    "shutdown.stayoff": "Shutdown and stay off",
  };
  return known[command] ?? command.replaceAll(".", " ").replace(/\b\w/g, (letter) => letter.toUpperCase());
}

export function disruptiveUpsCommand(command: string) {
  return command.startsWith("shutdown.")
    || /(^|\.)load\.(off|cycle)$/.test(command)
    || command === "test.battery.start.deep";
}
