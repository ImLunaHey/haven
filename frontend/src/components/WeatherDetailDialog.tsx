import { CalendarDays, Cloud, CloudRain, Droplets, Gauge, Thermometer, Wind, X } from "lucide-react";
import { useCallback, useMemo, useState } from "react";
import type { WeatherForecastPoint } from "../types";
import { summarizeWeatherDays } from "../weatherForecast";
import TimeSeriesChart from "./TimeSeriesChart";

export type WeatherMetric = "temperature" | "rain" | "humidity" | "pressure" | "cloud" | "wind";

const metrics: Array<{
  id: WeatherMetric;
  label: string;
  icon: typeof Thermometer;
  color: string;
  unit: string;
  digits: number;
  areaBaseline: "zero" | "data-min";
  value: (point: WeatherForecastPoint) => number | null;
}> = [
  { id: "temperature", label: "Temperature", icon: Thermometer, color: "#0ea5e9", unit: "°C", digits: 1, areaBaseline: "data-min", value: (point) => point.temperature },
  { id: "rain", label: "Rain chance", icon: CloudRain, color: "#2563eb", unit: "%", digits: 0, areaBaseline: "zero", value: (point) => point.precipitation_probability },
  { id: "humidity", label: "Humidity", icon: Droplets, color: "#06b6d4", unit: "%", digits: 0, areaBaseline: "data-min", value: (point) => point.humidity },
  { id: "pressure", label: "Pressure", icon: Gauge, color: "#8b5cf6", unit: " hPa", digits: 0, areaBaseline: "data-min", value: (point) => point.pressure },
  { id: "cloud", label: "Cloud cover", icon: Cloud, color: "#64748b", unit: "%", digits: 0, areaBaseline: "zero", value: (point) => point.cloud_coverage },
  { id: "wind", label: "Wind", icon: Wind, color: "#10b981", unit: " km/h", digits: 0, areaBaseline: "zero", value: (point) => point.wind_speed },
];

const weekdayFormatter = new Intl.DateTimeFormat(undefined, { weekday: "short" });
const fullDayFormatter = new Intl.DateTimeFormat(undefined, { weekday: "long", day: "numeric", month: "long" });

function shortDayLabel(date: Date) {
  return `${weekdayFormatter.format(date)} ${date.getDate()}`;
}

export default function WeatherDetailDialog({
  initialDayKey,
  initialMetric = "temperature",
  onClose,
  points,
}: {
  initialDayKey?: string;
  initialMetric?: WeatherMetric;
  onClose: () => void;
  points: WeatherForecastPoint[];
}) {
  const [dayKey, setDayKey] = useState<string | null>(initialDayKey ?? null);
  const [metricId, setMetricId] = useState<WeatherMetric>(initialMetric);
  const days = useMemo(
    () => summarizeWeatherDays(points, { includeCurrent: true, limit: 8 }),
    [points],
  );
  const selectedDay = days.find((day) => day.key === dayKey);
  const selectedPoints = selectedDay?.points ?? points;
  const metric = metrics.find((candidate) => candidate.id === metricId) ?? metrics[0];
  const chartData = useMemo(() => selectedPoints.map((point) => {
    const value = metric.value(point);
    return {
      id: `${metric.id}-${point.timestamp}`,
      timestamp: new Date(point.timestamp),
      value,
      detail: value == null ? "Unavailable" : `${value.toFixed(metric.digits)}${metric.unit}`,
    };
  }), [metric, selectedPoints]);
  const hasChartData = chartData.some((point) => point.value != null);
  const scopeLabel = selectedDay ? fullDayFormatter.format(selectedDay.date) : "the full forecast";
  const formatChartTime = useCallback((timestamp: Date) => (
    selectedDay
      ? timestamp.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })
      : timestamp.toLocaleDateString([], { weekday: "short", hour: "2-digit" })
  ), [selectedDay]);
  const formatChartValue = useCallback(
    (value: number) => `${value.toFixed(metric.digits)}${metric.unit}`,
    [metric],
  );
  const summary = selectedPoints.length === 0 ? null : {
    temperatureHigh: Math.max(...selectedPoints.map((point) => point.temperature)),
    temperatureLow: Math.min(...selectedPoints.map((point) => point.temperature)),
    precipitationProbability: Math.max(...selectedPoints.map((point) => point.precipitation_probability)),
    windSpeed: Math.max(...selectedPoints.map((point) => point.wind_speed)),
  };

  return (
    <section aria-labelledby="weather-detail-title">
      <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-xl">
        <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-sky-500/10 text-sky-500"><CalendarDays className="size-5" /></span>
        <div className="min-w-0 flex-1">
          <h2 className="m-0 text-sm font-semibold" id="weather-detail-title">Weather forecast details</h2>
          <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Hourly trends for {scopeLabel}</p>
        </div>
        <button aria-label="Close" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
      </header>

      <div className="grid gap-4 p-5 max-sm:p-4">
        <div aria-label="Forecast period" className="flex gap-1 overflow-x-auto rounded-lg bg-[var(--surface-muted)] p-1">
          <button aria-pressed={dayKey == null} className="shrink-0 rounded-md px-3 py-2 text-[9px] font-semibold aria-pressed:bg-[var(--surface)] aria-pressed:text-[var(--accent)] aria-pressed:shadow-sm" onClick={() => setDayKey(null)} type="button">All days</button>
          {days.map((day, index) => (
            <button aria-label={index === 0 ? "Today" : fullDayFormatter.format(day.date)} aria-pressed={dayKey === day.key} className="shrink-0 rounded-md px-3 py-2 text-[9px] font-semibold aria-pressed:bg-[var(--surface)] aria-pressed:text-[var(--accent)] aria-pressed:shadow-sm" key={day.key} onClick={() => setDayKey(day.key)} type="button">
              {index === 0 ? "Today" : shortDayLabel(day.date)}
            </button>
          ))}
        </div>

        <div aria-label="Weather chart" className="grid grid-cols-3 gap-1 rounded-lg bg-[var(--surface-muted)] p-1 sm:grid-cols-6">
          {metrics.map((candidate) => {
            const Icon = candidate.icon;
            return (
              <button aria-pressed={metricId === candidate.id} className="flex min-w-0 items-center justify-center gap-1.5 rounded-md px-2 py-2 text-[9px] font-semibold text-[var(--text-muted)] aria-pressed:bg-[var(--surface)] aria-pressed:text-[var(--accent)] aria-pressed:shadow-sm" key={candidate.id} onClick={() => setMetricId(candidate.id)} type="button">
                <Icon className="size-3.5 shrink-0" /><span className="truncate">{candidate.label}</span>
              </button>
            );
          })}
        </div>

        {summary && (
          <dl className="grid grid-cols-2 gap-2 sm:grid-cols-4" aria-label="Forecast summary">
            <Summary label="High" value={`${summary.temperatureHigh.toFixed(1)}°C`} />
            <Summary label="Low" value={`${summary.temperatureLow.toFixed(1)}°C`} />
            <Summary label="Rain chance" value={`${summary.precipitationProbability.toFixed(0)}%`} />
            <Summary label="Peak wind" value={`${summary.windSpeed.toFixed(0)} km/h`} />
          </dl>
        )}

        <section className="min-w-0 overflow-hidden rounded-xl border border-[var(--separator)]" aria-label={`${metric.label} forecast graph`}>
          <div className="border-b border-[var(--separator)] px-4 py-3">
            <h3 className="m-0 text-xs font-semibold">{metric.label}</h3>
            <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Hourly forecast · {scopeLabel}</p>
          </div>
          {hasChartData ? (
            <div className="h-80 min-w-0 p-3">
              <TimeSeriesChart
                ariaDescription={`Vertical axis: ${metric.label} (${metric.unit.trim()}). Horizontal axis: forecast time.`}
                ariaLabel={`${metric.label} forecast chart for ${scopeLabel}`}
                formatX={formatChartTime}
                formatY={formatChartValue}
                height={300}
                series={[{ id: metric.id, label: metric.label, color: metric.color, area: true, areaBaseline: metric.areaBaseline, data: chartData }]}
                xLabel="Forecast time"
                yLabel={`${metric.label} (${metric.unit.trim()})`}
              />
            </div>
          ) : (
            <p className="m-0 p-6 text-center text-xs text-[var(--text-muted)]">This provider has no {metric.label.toLowerCase()} values for the selected period.</p>
          )}
        </section>
      </div>
    </section>
  );
}

function Summary({ label, value }: { label: string; value: string }) {
  return <div className="rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3"><dt className="text-[9px] text-[var(--text-muted)]">{label}</dt><dd className="m-0 mt-1 text-sm font-semibold">{value}</dd></div>;
}
