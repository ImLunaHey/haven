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
import { useWeatherQuery } from "../queries/useWeatherQuery";

const weatherGeneratedFormatter = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });
const weatherPointFormatter = new Intl.DateTimeFormat(undefined, { weekday: "short", hour: "2-digit" });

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

export default function WeatherPanel({ hours = 48 }: { hours?: 24 | 48 }) {
  const { data, isPending, isError } = useWeatherQuery(hours);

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
  const points = data.points
    .filter((_, index) => index % 6 === 0)
    .slice(0, hours / 6);
  const generated = weatherGeneratedFormatter.format(new Date(data.generated_at));

  return (
    <section className="col-span-full overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <div className="grid gap-5 p-5 lg:grid-cols-[minmax(250px,.65fr)_minmax(0,1.35fr)]">
        <div className="min-w-0">
          <div className="flex items-start justify-between gap-4">
            <div>
              <p className="m-0 text-[9px] font-bold uppercase tracking-[.1em] text-sky-500">Outside now</p>
              <div className="mt-1 flex items-center gap-3">
                {forecastIcon(current.condition, "size-10 shrink-0 text-sky-500")}
                <strong className="text-4xl font-semibold tracking-tight tabular-nums">{current.temperature.toFixed(1)}{data.unit}</strong>
              </div>
              <p className="mb-0 mt-1.5 text-xs text-[var(--text-muted)]">{conditionLabel(current.condition)} · updated {generated}</p>
            </div>
            <span className="rounded-full bg-sky-500/10 px-2.5 py-1 text-[10px] font-semibold text-sky-600 [[data-theme=dark]_&]:text-sky-400">
              {metric(current.precipitation_probability, "%")} rain
            </span>
          </div>
          <div className="mt-5 grid grid-cols-2 gap-2">
            <div className="rounded-lg bg-[var(--surface-muted)] p-3">
              <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Droplets className="size-3" />Humidity</span>
              <strong className="mt-1 block text-sm font-semibold tabular-nums">{metric(current.humidity, "%")}</strong>
            </div>
            <div className="rounded-lg bg-[var(--surface-muted)] p-3">
              <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Gauge className="size-3" />Pressure</span>
              <strong className="mt-1 block text-sm font-semibold tabular-nums">{metric(current.pressure, " hPa")}</strong>
            </div>
            <div className="rounded-lg bg-[var(--surface-muted)] p-3">
              <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Cloud className="size-3" />Cloud cover</span>
              <strong className="mt-1 block text-sm font-semibold tabular-nums">{metric(current.cloud_coverage, "%")}</strong>
            </div>
            <div className="rounded-lg bg-[var(--surface-muted)] p-3">
              <span className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Wind className="size-3" />Wind</span>
              <strong className="mt-1 block text-sm font-semibold tabular-nums">{metric(current.wind_speed, " km/h")}</strong>
            </div>
          </div>
        </div>

        <div className="min-w-0 border-t border-[var(--separator)] pt-4 lg:border-l lg:border-t-0 lg:pl-5 lg:pt-0">
          <div className="mb-3 flex items-center justify-between gap-3">
            <div>
              <h2 className="m-0 text-sm font-semibold">Next {hours} hours</h2>
              <p className="mb-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Six-hour intervals from the configured local provider.</p>
            </div>
            <Umbrella className="size-4 shrink-0 text-sky-500" />
          </div>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-4 xl:grid-cols-8">
            {points.map((point) => (
              <div className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-2 py-3 text-center" key={point.timestamp}>
                <time className="block truncate text-[9px] text-[var(--text-muted)]" dateTime={point.timestamp}>
                  {weatherPointFormatter.format(new Date(point.timestamp))}
                </time>
                <span title={conditionLabel(point.condition)}>{forecastIcon(point.condition, "mx-auto my-2 size-5 text-sky-500")}</span>
                <strong className="block text-xs font-semibold tabular-nums">{point.temperature.toFixed(1)}{data.unit}</strong>
                <small className="mt-1 flex items-center justify-center gap-1 text-[9px] text-[var(--text-muted)]"><CloudRain className="size-2.5" />{point.precipitation_probability.toFixed(0)}%</small>
              </div>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
