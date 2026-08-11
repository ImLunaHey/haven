import type { Capability, Device } from "../types";

const controlKinds = new Set([
  "switch",
  "brightness",
  "infrared_brightness",
  "color_temperature",
  "color_hue",
  "color_saturation",
  "effect",
  "fan",
  "fan_percentage",
  "fan_preset_mode",
  "fan_direction",
]);

export function isLightingPanelCapability(capability: Capability) {
  return controlKinds.has(capability.kind);
}

export function supportsLightingDevicePanel(device: Device) {
  const kinds = new Set(device.capabilities.map((capability) => capability.kind));
  return kinds.has("brightness") || kinds.has("color_temperature") || kinds.has("color_hue") || kinds.has("effect") || kinds.has("fan_percentage");
}
