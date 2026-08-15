import { describe, expect, it } from "vitest";
import type { WeatherForecastPoint } from "./types";
import { summarizeWeatherDays, weatherDayKey } from "./weatherForecast";

function point(timestamp: string, temperature: number, condition = "sunny"): WeatherForecastPoint {
  return {
    timestamp,
    condition,
    temperature,
    temperature_low: temperature,
    precipitation_probability: temperature,
    wind_speed: temperature,
    wind_bearing: 0,
    humidity: 50,
    pressure: 1015,
    cloud_coverage: 10,
    precipitation: 0,
    dew_point: 5,
    uv_index: 1,
    visibility: 20_000,
  };
}

describe("weather forecast presentation", () => {
  it("groups future local days and derives bounded daily summaries", () => {
    const points = [
      point("2026-08-15T09:00:00Z", 20),
      point("2026-08-16T06:00:00Z", 14, "cloudy"),
      point("2026-08-16T12:00:00Z", 24, "partly_cloudy"),
      point("2026-08-16T18:00:00Z", 17, "rainy"),
      point("2026-08-17T12:00:00Z", 22),
    ];

    const days = summarizeWeatherDays(points, { limit: 1 });

    expect(days).toHaveLength(1);
    expect(days[0]).toMatchObject({
      condition: "partly_cloudy",
      temperatureHigh: 24,
      temperatureLow: 14,
      precipitationProbability: 24,
      windSpeed: 24,
    });
    expect(days[0].key).toBe(weatherDayKey("2026-08-16T12:00:00Z"));
  });
});
