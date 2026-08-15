import type { WeatherForecastPoint } from "./types";

export type WeatherDaySummary = {
  key: string;
  date: Date;
  points: WeatherForecastPoint[];
  condition: string;
  temperatureHigh: number;
  temperatureLow: number;
  precipitationProbability: number;
  windSpeed: number;
};

export function weatherDayKey(timestamp: string) {
  const date = new Date(timestamp);
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

export function summarizeWeatherDays(
  points: WeatherForecastPoint[],
  { includeCurrent = false, limit = 6 }: { includeCurrent?: boolean; limit?: number } = {},
) {
  const currentKey = points[0] ? weatherDayKey(points[0].timestamp) : null;
  const groups = new Map<string, WeatherForecastPoint[]>();
  for (const point of points) {
    const key = weatherDayKey(point.timestamp);
    if (!includeCurrent && key === currentKey) continue;
    const group = groups.get(key) ?? [];
    group.push(point);
    groups.set(key, group);
  }

  return Array.from(groups, ([key, dayPoints]): WeatherDaySummary => {
    const representative = dayPoints.reduce((closest, point) => {
      const distance = Math.abs(new Date(point.timestamp).getHours() - 12);
      const closestDistance = Math.abs(new Date(closest.timestamp).getHours() - 12);
      return distance < closestDistance ? point : closest;
    });
    return {
      key,
      date: new Date(dayPoints[0].timestamp),
      points: dayPoints,
      condition: representative.condition,
      temperatureHigh: Math.max(...dayPoints.map((point) => point.temperature)),
      temperatureLow: Math.min(...dayPoints.map((point) => point.temperature)),
      precipitationProbability: Math.max(...dayPoints.map((point) => point.precipitation_probability)),
      windSpeed: Math.max(...dayPoints.map((point) => point.wind_speed)),
    };
  }).slice(0, limit);
}
