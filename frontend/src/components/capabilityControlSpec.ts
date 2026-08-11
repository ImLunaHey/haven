import type { Capability } from "../types";

export type NumericControlSpec = {
  min: number;
  max: number;
  step: number;
};

export function supportsInlineCapabilityControl(capability: Capability) {
  if (
    capability.kind === "switch"
    && ["display", "screen", "indicator"].includes(capability.name.trim().toLowerCase())
  ) {
    return false;
  }
  return (
    typeof capability.value === "boolean"
    || typeof capability.value === "number"
    || typeof capability.value === "string"
  );
}

const percentageKinds = new Set<Capability["kind"]>([
  "brightness",
  "infrared_brightness",
  "color_saturation",
  "fan_percentage",
  "cover_position",
  "cover_tilt",
  "valve_position",
  "target_humidity",
  "media_volume",
  "update_progress",
]);

export function numericControlSpec(
  capability: Capability,
): NumericControlSpec | null {
  if (percentageKinds.has(capability.kind)) {
    return { min: 0, max: 100, step: 1 };
  }
  if (capability.kind === "color_hue") {
    return { min: 0, max: 360, step: 1 };
  }
  if (capability.kind === "color_x" || capability.kind === "color_y") {
    return { min: 0, max: 1, step: 0.01 };
  }
  if (capability.kind === "color_temperature") {
    return { min: 153, max: 500, step: 1 };
  }
  if (capability.kind === "audio_bass" || capability.kind === "audio_treble") {
    return { min: -10, max: 10, step: 1 };
  }
  if (
    capability.kind === "target_temperature" ||
    capability.kind === "target_temperature_high" ||
    capability.kind === "target_temperature_low"
  ) {
    return { min: 5, max: 35, step: 0.5 };
  }
  return null;
}

export function formatControlValue(capability: Capability, value: number) {
  if (capability.unit) {
    return `${Number.isInteger(value) ? value : value.toFixed(1)}${capability.unit}`;
  }
  return String(value);
}
