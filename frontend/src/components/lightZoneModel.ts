import type { LightColor } from "../types";

export type LightZonePreset = "warm" | "rainbow" | "calm" | "bright";

export function lightColorToHex(color: LightColor) {
  const hue = ((color.hue % 360) + 360) % 360;
  const saturation = Math.max(0, Math.min(100, color.saturation)) / 100;
  const value = Math.max(0, Math.min(100, color.brightness)) / 100;
  const chroma = value * saturation;
  const segment = hue / 60;
  const x = chroma * (1 - Math.abs((segment % 2) - 1));
  const [red, green, blue] = segment < 1 ? [chroma, x, 0] : segment < 2 ? [x, chroma, 0] : segment < 3 ? [0, chroma, x] : segment < 4 ? [0, x, chroma] : segment < 5 ? [x, 0, chroma] : [chroma, 0, x];
  const match = value - chroma;
  return `#${[red, green, blue].map((channel) => Math.round((channel + match) * 255).toString(16).padStart(2, "0")).join("")}`;
}

export function hexToLightColor(hex: string, previous: LightColor): LightColor {
  const channels = /^#([0-9a-f]{6})$/i.exec(hex)?.[1].match(/.{2}/g)?.map((value) => Number.parseInt(value, 16) / 255);
  if (!channels || channels.length !== 3) return previous;
  const [red, green, blue] = channels;
  const maximum = Math.max(red, green, blue);
  const minimum = Math.min(red, green, blue);
  const delta = maximum - minimum;
  let hue = 0;
  if (delta > 0) {
    if (maximum === red) hue = 60 * (((green - blue) / delta) % 6);
    else if (maximum === green) hue = 60 * ((blue - red) / delta + 2);
    else hue = 60 * ((red - green) / delta + 4);
  }
  return {
    hue: (hue + 360) % 360,
    saturation: maximum === 0 ? 0 : delta / maximum * 100,
    brightness: maximum * 100,
    kelvin: previous.kelvin,
  };
}

export function applyLightZonePreset(colors: LightColor[], preset: LightZonePreset): LightColor[] {
  return colors.map((color, index) => {
    if (preset === "rainbow") return { ...color, hue: index / Math.max(1, colors.length) * 360, saturation: 90, brightness: 80 };
    if (preset === "calm") return { ...color, hue: 205 + index / Math.max(1, colors.length) * 35, saturation: 55, brightness: 45 };
    if (preset === "bright") return { ...color, hue: 38, saturation: 8, brightness: 100, kelvin: 4_000 };
    return { ...color, hue: 32, saturation: 42, brightness: 62, kelvin: 2_700 };
  });
}
