export type AirQualityLevel = {
  id: string;
  label: string;
  detail: string;
  tone: string;
  dot: string;
};

export const AIR_QUALITY_LEVELS: AirQualityLevel[] = [
  { id: "good", label: "Good", detail: "Air is clean and comfortable.", tone: "bg-emerald-500/10 text-emerald-500", dot: "bg-emerald-500" },
  { id: "fair", label: "Fair", detail: "Minor pollutants are present.", tone: "bg-lime-500/10 text-lime-500", dot: "bg-lime-500" },
  { id: "moderate", label: "Moderate", detail: "Ventilation may improve the room.", tone: "bg-amber-500/10 text-amber-500", dot: "bg-amber-500" },
  { id: "poor", label: "Poor", detail: "Ventilate and investigate likely sources.", tone: "bg-orange-500/10 text-orange-500", dot: "bg-orange-500" },
  { id: "very_poor", label: "Very poor", detail: "Take action to improve the air now.", tone: "bg-red-500/10 text-red-500", dot: "bg-red-500" },
  { id: "extremely_poor", label: "Extremely poor", detail: "Avoid prolonged exposure and ventilate safely.", tone: "bg-fuchsia-500/10 text-fuchsia-500", dot: "bg-fuchsia-500" },
];

export function normalizeAirQuality(value: string) {
  return value.trim().toLowerCase().replaceAll(" ", "_");
}

export function airQualityLevel(value: string) {
  const normalized = normalizeAirQuality(value);
  return AIR_QUALITY_LEVELS.find((level) => level.id === normalized) ?? {
    id: normalized || "unknown",
    label: "Unknown",
    detail: "Waiting for a complete air-quality assessment.",
    tone: "bg-[var(--surface-muted)] text-[var(--text-muted)]",
    dot: "bg-[var(--text-muted)]",
  };
}
