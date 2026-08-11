import type { LightColor } from "./types";
import type { Value } from "./types";

export function isStringList(value: Value): value is string[] {
  return Array.isArray(value) && value.every((item) => typeof item === "string");
}

export function isLightColor(value: unknown): value is LightColor {
  return typeof value === "object" && value !== null
    && typeof (value as LightColor).hue === "number"
    && typeof (value as LightColor).saturation === "number"
    && typeof (value as LightColor).brightness === "number"
    && typeof (value as LightColor).kelvin === "number";
}

export function isLightColors(value: Value): value is LightColor[] {
  return Array.isArray(value) && value.length > 0 && value.every(isLightColor);
}
