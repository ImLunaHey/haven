import type { LightColor, LightingEffect, LightingEffectMode } from "../types";

export const lightingEffectLabels: Record<LightingEffectMode, string> = {
  off: "Off",
  move: "Move",
  morph: "Morph",
  flame: "Flame",
  sky_sunrise: "Sky · Sunrise",
  sky_sunset: "Sky · Sunset",
  sky_clouds: "Sky · Clouds",
};

const morphPalette: LightColor[] = [
  { hue: 205, saturation: 72, brightness: 72, kelvin: 3_500 },
  { hue: 270, saturation: 65, brightness: 62, kelvin: 3_500 },
  { hue: 330, saturation: 58, brightness: 68, kelvin: 3_500 },
  { hue: 175, saturation: 60, brightness: 70, kelvin: 3_500 },
];

const skyPalette: LightColor[] = [
  { hue: 205, saturation: 48, brightness: 82, kelvin: 6_000 },
  { hue: 225, saturation: 72, brightness: 18, kelvin: 3_500 },
  { hue: 215, saturation: 58, brightness: 35, kelvin: 4_500 },
  { hue: 24, saturation: 72, brightness: 55, kelvin: 2_500 },
  { hue: 42, saturation: 35, brightness: 100, kelvin: 3_500 },
  { hue: 48, saturation: 18, brightness: 100, kelvin: 4_500 },
];

export function effectWithMode(effect: LightingEffect, mode: LightingEffectMode): LightingEffect {
  if (mode === "move") return { ...effect, mode, direction: effect.direction ?? "forward", palette: [] };
  if (mode === "flame") return { ...effect, mode, direction: null, palette: [] };
  if (mode === "morph") return { ...effect, mode, direction: null, palette: effect.palette.length ? effect.palette : morphPalette };
  if (mode.startsWith("sky_")) return { ...effect, mode, direction: null, palette: effect.palette.length >= 6 ? effect.palette : skyPalette };
  return { ...effect, mode };
}

