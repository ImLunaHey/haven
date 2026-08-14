import {
  Battery,
  Blinds,
  Bot,
  Camera,
  CircleGauge,
  Droplets,
  Fan,
  Lightbulb,
  LockKeyhole,
  Plug,
  Printer,
  Radio,
  RotateCw,
  ShieldAlert,
  Sun,
  Thermometer,
  Tv,
  Wind,
  type LucideIcon,
} from "lucide-react";
import type { Automation, Capability, Device, Scene, Value } from "./types";
import { isButtonConfiguration, isLightColors, isLightMatrix, isLightingEffect, isStringList } from "./capabilityValues";

const capabilityNumberFormatter = new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 });

const historicalKinds = new Set([
  "temperature",
  "humidity",
  "power",
  "energy",
  "air_quality",
  "aqi",
  "carbon_dioxide",
  "pm1",
  "pm25",
  "pm10",
  "illuminance",
  "battery",
  "signal_strength",
  "water",
]);

export function historicalCapabilities(device: Device) {
  return device.capabilities.filter(
    (capability) =>
      typeof capability.value === "number" &&
      (capability.state_class != null || historicalKinds.has(capability.kind)),
  );
}

export function formatCapabilityValue(capability?: Capability) {
  if (!capability) return "Not reported";
  if (typeof capability.value === "boolean") {
    if (["contact", "door", "garage_door", "opening", "window"].includes(capability.kind)) {
      return capability.value ? "Open" : "Closed";
    }
    if (capability.kind === "lock") return capability.value ? "Locked" : "Unlocked";
    if (["occupancy", "presence", "motion", "smoke", "moisture_detected", "gas_detected"].includes(capability.kind)) {
      return capability.value ? "Detected" : "Clear";
    }
    return capability.value ? "On" : "Off";
  }
  if (typeof capability.value === "number") {
    return formatCapabilityStateValue(capability.value, capability.unit);
  }
  if (Array.isArray(capability.value)) {
    if (isLightColors(capability.value)) return `${capability.value.length} zones`;
    if (isStringList(capability.value)) return capability.value.map((value) => value.replaceAll("_", " ")).join(", ");
  }
  if (isLightMatrix(capability.value)) return `${capability.value.tiles.length} ${capability.value.tiles.length === 1 ? "panel" : "panels"}`;
  if (isLightingEffect(capability.value)) return effectLabel(capability.value.mode);
  if (isButtonConfiguration(capability.value)) return `${capability.value.haptic_duration_ms}ms haptics`;
  if (typeof capability.value !== "string") return "Structured state";
  return capability.value.replaceAll("_", " ");
}

export function formatCapabilityStateValue(value: Value, unit?: string | null) {
  if (typeof value === "boolean") return value ? "On" : "Off";
  if (typeof value === "number") {
    return `${capabilityNumberFormatter.format(value)}${unit ?? ""}`;
  }
  if (typeof value === "string") return `${value.replaceAll("_", " ")}${unit ?? ""}`;
  if (isLightColors(value)) return `${value.length} zones`;
  if (isStringList(value)) return value.map((item) => item.replaceAll("_", " ")).join(", ");
  if (isLightMatrix(value)) {
    const pixelCount = value.tiles.reduce((total, tile) => total + tile.colors.length, 0);
    return `${value.tiles.length} ${value.tiles.length === 1 ? "panel" : "panels"} · ${pixelCount} pixels`;
  }
  if (isLightingEffect(value)) return `${effectLabel(value.mode)} · ${formatEffectSpeed(value.speed_ms)}`;
  if (isButtonConfiguration(value)) return `Button backlight · ${value.haptic_duration_ms}ms haptics`;
  return "Structured state";
}

function effectLabel(mode: string) {
  if (mode === "off") return "Effect off";
  return mode.replaceAll("_", " ").replace(/\b\w/g, (character) => character.toUpperCase());
}

function formatEffectSpeed(speedMs: number) {
  const seconds = speedMs / 1_000;
  return `${Number.isInteger(seconds) ? seconds : seconds.toFixed(1)}s cycle`;
}

export function deviceIcon(device: Device): LucideIcon {
  const kinds = new Set(device.capabilities.map((capability) => capability.kind));
  if (device.capabilities.some((capability) => capability.name.toLowerCase() === "under-voltage detected")) return ShieldAlert;
  if (device.capabilities.some((capability) => capability.name.toLowerCase() === "printer state")) return Printer;
  if (kinds.has("vacuum_state") || kinds.has("lawn_mower_state")) return Bot;
  if (kinds.has("dimmer_event")) return RotateCw;
  if (kinds.has("camera_stream") || kinds.has("snapshot")) return Camera;
  if (kinds.has("lock")) return LockKeyhole;
  if (kinds.has("cover_position") || kinds.has("cover_tilt")) return Blinds;
  if (kinds.has("fan") || kinds.has("fan_percentage")) return Fan;
  if (kinds.has("media") || kinds.has("media_state")) return Tv;
  if (["air_quality", "aqi", "carbon_dioxide", "pm1", "pm25", "pm10"].some((kind) => kinds.has(kind as Capability["kind"]))) return Wind;
  if (kinds.has("temperature") || kinds.has("target_temperature")) return Thermometer;
  if (kinds.has("illuminance")) return Sun;
  if (kinds.has("humidity") || kinds.has("moisture") || kinds.has("moisture_detected")) return Droplets;
  if (kinds.has("smoke") || kinds.has("carbon_monoxide") || kinds.has("gas_detected") || kinds.has("safety")) return ShieldAlert;
  if (kinds.has("battery")) return Battery;
  if (kinds.has("power") || kinds.has("energy") || kinds.has("plug")) return Plug;
  if (kinds.has("switch") || kinds.has("brightness")) return Lightbulb;
  if (kinds.has("signal_strength") || kinds.has("connectivity")) return Radio;
  return CircleGauge;
}

export function relatedAutomations(device: Device, automations: Automation[]) {
  const capabilityIds = new Set(device.capabilities.map((capability) => capability.id));
  return automations.filter((automation) => {
    const triggerRelated = "capability_id" in automation.trigger && capabilityIds.has(automation.trigger.capability_id);
    const conditionRelated = automation.conditions.some((condition) => {
      if ("capability_id" in condition) return capabilityIds.has(condition.capability_id);
      if ("left_capability_id" in condition) {
        return capabilityIds.has(condition.left_capability_id) || capabilityIds.has(condition.right_capability_id);
      }
      return false;
    });
    const actionRelated = automation.actions.some(
      (action) => action.type === "set_capability" && (action.device_id === device.id || capabilityIds.has(action.capability_id)),
    );
    return triggerRelated || conditionRelated || actionRelated;
  });
}

export function relatedScenes(device: Device, scenes: Scene[]) {
  const capabilityIds = new Set(device.capabilities.map((capability) => capability.id));
  return scenes.filter((scene) =>
    scene.actions.some(
      (action) => action.device_id === device.id || capabilityIds.has(action.capability_id),
    ),
  );
}
