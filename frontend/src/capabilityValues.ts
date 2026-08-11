import type { LightColor, LightMatrix, LightMatrixTile } from "./types";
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

function isLightMatrixTile(value: unknown): value is LightMatrixTile {
  if (typeof value !== "object" || value === null) return false;
  const tile = value as LightMatrixTile;
  return Number.isInteger(tile.index) && Number.isInteger(tile.width) && Number.isInteger(tile.height)
    && tile.width > 0 && tile.width <= 8 && tile.height > 0 && tile.height <= 8
    && Number.isFinite(tile.x) && Number.isFinite(tile.y)
    && Array.isArray(tile.colors) && tile.colors.length === tile.width * tile.height
    && tile.colors.every(isLightColor);
}

export function isLightMatrix(value: Value): value is LightMatrix {
  if (typeof value !== "object" || value === null || !("tiles" in value)) return false;
  const tiles = (value as LightMatrix).tiles;
  return Array.isArray(tiles) && tiles.length > 0 && tiles.length <= 16
    && tiles.every((tile, index) => isLightMatrixTile(tile) && tile.index === index);
}
