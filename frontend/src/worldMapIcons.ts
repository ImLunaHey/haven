import * as L from "leaflet";

const trainIconCache = new Map<string, L.DivIcon>();
const stationIconCache = new Map<string, L.DivIcon>();

export function trainIcon(color: string, heading: number) {
  const safeColor = /^#[0-9a-f]{6}$/i.test(color) ? color : "#64748b";
  const safeHeading = Math.round(heading / 5) * 5;
  const key = `${safeColor}:${safeHeading}`;
  const cached = trainIconCache.get(key);
  if (cached) return cached;
  const icon = L.divIcon({
    className: "haven-train-icon",
    html: `<span style="display:grid;width:28px;height:28px;place-items:center;border:2px solid ${safeColor};border-radius:9px;background:white;box-shadow:0 2px 7px #0f172a55;transform:rotate(${safeHeading}deg)"><svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="${safeColor}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2 7 6v10a3 3 0 0 0 3 3h4a3 3 0 0 0 3-3V6l-5-4Z"/><path d="M8 11h8M9 15h.01M15 15h.01M9 22l2-3M15 22l-2-3"/></svg></span>`,
    iconAnchor: [14, 14],
    iconSize: [28, 28],
    popupAnchor: [0, -15],
  });
  trainIconCache.set(key, icon);
  return icon;
}

export function stationIcon(colors: string[]) {
  const safeColors = colors.filter((color) => /^#[0-9a-f]{6}$/i.test(color));
  const key = safeColors.join(":") || "default";
  const cached = stationIconCache.get(key);
  if (cached) return cached;
  const ring = safeColors.length > 1
    ? `conic-gradient(${safeColors.map((color, index) => `${color} ${index / safeColors.length * 100}% ${(index + 1) / safeColors.length * 100}%`).join(",")})`
    : safeColors[0] ?? "#334155";
  const icon = L.divIcon({
    className: "haven-station-icon",
    html: `<span aria-hidden="true" style="display:grid;width:18px;height:18px;place-items:center;border:1.5px solid #0f172a;border-radius:50%;background:${ring};box-shadow:0 1px 4px #0f172a66"><span style="display:block;width:9px;height:9px;border:2px solid white;border-radius:50%;background:#f8fafc"></span><span style="position:absolute;left:0;top:7px;width:18px;height:4px;border:1px solid white;border-radius:2px;background:#1e3a5f"></span></span>`,
    iconAnchor: [9, 9],
    iconSize: [18, 18],
    popupAnchor: [0, -10],
  });
  stationIconCache.set(key, icon);
  return icon;
}
