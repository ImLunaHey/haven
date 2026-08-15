import {
  Cloud,
  CloudFog,
  CloudLightning,
  CloudRain,
  CloudSun,
  Droplets,
  Gauge,
  Snowflake,
  Sun,
  Umbrella,
  Wind,
} from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import { openHavenDialog } from "../dialogs";
import { useWeatherQuery } from "../queries/useWeatherQuery";
import { summarizeWeatherDays } from "../weatherForecast";
import WeatherDetailDialog, { type WeatherMetric } from "./WeatherDetailDialog";

const weatherGeneratedFormatter = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });
const weatherWeekdayFormatter = new Intl.DateTimeFormat(undefined, { weekday: "short" });

function weatherDayLabel(date: Date) {
  return `${weatherWeekdayFormatter.format(date)} ${date.getDate()}`;
}

function forecastIcon(condition: string, className: string) {
  if (condition.includes("lightning")) return <CloudLightning className={className} />;
  if (condition.includes("snow")) return <Snowflake className={className} />;
  if (condition.includes("rain")) return <CloudRain className={className} />;
  if (condition.includes("fog")) return <CloudFog className={className} />;
  if (condition === "cloudy") return <Cloud className={className} />;
  if (condition.includes("partly")) return <CloudSun className={className} />;
  return <Sun className={className} />;
}

function conditionLabel(condition: string) {
  return condition
    .split("_")
    .map((word) => `${word.charAt(0).toUpperCase()}${word.slice(1)}`)
    .join(" ");
}

function metric(value: number | null | undefined, suffix: string, digits = 0) {
  return value == null ? "—" : `${value.toFixed(digits)}${suffix}`;
}

export default function WeatherPanel() {
  const dialogs = useManager();
  const { data, isPending, isError } = useWeatherQuery(168);

  if (isPending) {
    return (
      <section className="col-span-full min-h-64 animate-pulse rounded-xl border border-[var(--separator)] bg-[var(--surface)]" aria-label="Loading weather forecast" />
    );
  }
  if (isError || !data?.points.length) {
    return (
      <section className="col-span-full rounded-xl border border-[var(--separator)] bg-[var(--surface)] p-5 text-sm text-[var(--text-muted)]" role="alert">
        The local forecast is temporarily unavailable.
      </section>
    );
  }

  const current = data.points[0];
  const days = summarizeWeatherDays(data.points);
  const generated = weatherGeneratedFormatter.format(new Date(data.generated_at));
  const openDetails = (initialMetric: WeatherMetric, initialDayKey?: string) => {
    openHavenDialog(dialogs, {
      id: "weather-detail",
      ariaLabel: "Weather forecast details",
      size: "xl",
      render: (close) => <WeatherDetailDialog initialDayKey={initialDayKey} initialMetric={initialMetric} onClose={close} points={data.points} />,
    });
  };

  return (
    <section className="col-span-full overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <div className="grid gap-5 p-5 lg:grid-cols-[minmax(250px,.65fr)_minmax(0,1.35fr)]">
        <div className="min-w-0">
          <div className="flex items-start justify-between gap-4">
            <div>
              <p className="m-0 text-[9px] font-bold uppercase tracking-[.1em] text-sky-500">Outside now</p>
              <button aria-label="Open temperature forecast chart" className="mt-1 flex items-center gap-3 rounded-md border-0 bg-transparent p-0 text-left text-[var(--text)] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[var(--accent)]" onClick={() => openDetails("temperature")} type="button">
                {forecastIcon(current.condition, "size-10 shrink-0 text-sky-500")}
                <strong className="text-4xl font-semibold tracking-tight tabular-nums">{current.temperature.toFixed(1)}{data.unit}</strong>
              </button>
              <p className="mb-0 mt-1.5 text-xs text-[var(--text-muted)]">{conditionLabel(current.condition)} · updated {generated}</p>
            </div>
            <button aria-label="Open rain chance forecast chart" className="rounded-full border-0 bg-sky-500/10 px-2.5 py-1 text-[10px] font-semibold text-sky-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)] [[data-theme=dark]_&]:text-sky-400" onClick={() => openDetails("rain")} type="button">
              {metric(current.precipitation_probability, "%")} rain
            </button>
          </div>
          <div className="mt-5 grid grid-cols-2 gap-2">
            <button aria-label="Open humidity forecast chart" className="rounded-lg border-0 bg-[var(--surface-muted)] p-3 text-left text-[var(--text)] hover:ring-1 hover:ring-[var(--separator)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]" onClick={() => openDetails("humidity")} type="button">
              <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Droplets className="size-3" />Humidity</span>
              <strong className="mt-1 block text-sm font-semibold tabular-nums">{metric(current.humidity, "%")}</strong>
            </button>
            <button aria-label="Open pressure forecast chart" className="rounded-lg border-0 bg-[var(--surface-muted)] p-3 text-left text-[var(--text)] hover:ring-1 hover:ring-[var(--separator)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]" onClick={() => openDetails("pressure")} type="button">
              <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Gauge className="size-3" />Pressure</span>
              <strong className="mt-1 block text-sm font-semibold tabular-nums">{metric(current.pressure, " hPa")}</strong>
            </button>
            <button aria-label="Open cloud cover forecast chart" className="rounded-lg border-0 bg-[var(--surface-muted)] p-3 text-left text-[var(--text)] hover:ring-1 hover:ring-[var(--separator)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]" onClick={() => openDetails("cloud")} type="button">
              <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Cloud className="size-3" />Cloud cover</span>
              <strong className="mt-1 block text-sm font-semibold tabular-nums">{metric(current.cloud_coverage, "%")}</strong>
            </button>
            <button aria-label="Open wind forecast chart" className="rounded-lg border-0 bg-[var(--surface-muted)] p-3 text-left text-[var(--text)] hover:ring-1 hover:ring-[var(--separator)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]" onClick={() => openDetails("wind")} type="button">
              <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Wind className="size-3" />Wind</span>
              <strong className="mt-1 block text-sm font-semibold tabular-nums">{metric(current.wind_speed, " km/h")}</strong>
            </button>
          </div>
        </div>

        <div className="min-w-0 border-t border-[var(--separator)] pt-4 lg:border-l lg:border-t-0 lg:pl-5 lg:pt-0">
          <div className="mb-3 flex items-center justify-between gap-3">
            <div>
              <h2 className="m-0 text-sm font-semibold">Next {days.length} days</h2>
              <p className="mb-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Daily highs, lows and the highest chance of rain.</p>
            </div>
            <Umbrella className="size-4 shrink-0 text-sky-500" />
          </div>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-3 xl:grid-cols-6">
            {days.map((day) => (
              <button aria-label={`Open ${weatherDayLabel(day.date)} forecast details: high ${day.temperatureHigh.toFixed(0)} degrees, low ${day.temperatureLow.toFixed(0)} degrees, ${day.precipitationProbability.toFixed(0)}% chance of rain`} className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-2 py-3 text-center text-[var(--text)] transition hover:border-[var(--text-muted)] hover:bg-[var(--surface)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]" key={day.key} onClick={() => openDetails("temperature", day.key)} type="button">
                <time className="block truncate text-[9px] text-[var(--text-muted)]" dateTime={day.key}>
                  {weatherDayLabel(day.date)}
                </time>
                <span title={conditionLabel(day.condition)}>{forecastIcon(day.condition, "mx-auto my-2 size-5 text-sky-500")}</span>
                <strong className="block text-xs font-semibold tabular-nums">{day.temperatureHigh.toFixed(0)}° <span className="font-normal text-[var(--text-muted)]">{day.temperatureLow.toFixed(0)}°</span></strong>
                <small className="mt-1 flex items-center justify-center gap-1 text-[9px] text-[var(--text-muted)]"><CloudRain className="size-2.5" />{day.precipitationProbability.toFixed(0)}%</small>
              </button>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
