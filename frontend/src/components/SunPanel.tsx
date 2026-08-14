import { ArrowDownRight, ArrowUpRight, Clock3, Sunrise, Sunset, Sun } from "lucide-react";
import { useSunQuery } from "../queries/useSunQuery";
import type { SunOverview } from "../types";

const sunTimeFormatter = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });

const eventLabels: Array<[keyof SunOverview, string]> = [
  ["next_dawn", "Dawn"],
  ["next_sunrise", "Sunrise"],
  ["next_noon", "Solar noon"],
  ["next_sunset", "Sunset"],
  ["next_dusk", "Dusk"],
  ["next_midnight", "Solar midnight"],
];

function eventTime(value: SunOverview[keyof SunOverview]) {
  if (typeof value !== "string") return "—";
  return sunTimeFormatter.format(new Date(value));
}

function nextEventCopy(sun: SunOverview) {
  const value = sun.state === "above_horizon" ? sun.next_sunset : sun.next_sunrise;
  const label = sun.state === "above_horizon" ? "Sunset" : "Sunrise";
  if (!value) return "Solar events are limited at this latitude right now.";
  const minutes = Math.max(0, Math.round((new Date(value).getTime() - Date.now()) / 60_000));
  if (minutes < 60) return `${label} in ${minutes} min`;
  const hours = Math.floor(minutes / 60);
  const remainder = minutes % 60;
  return `${label} in ${hours} hr${remainder ? ` ${remainder} min` : ""}`;
}

export default function SunPanel() {
  const { data, isPending, isError } = useSunQuery();

  if (isPending) {
    return (
      <section className="col-span-full min-h-64 animate-pulse rounded-xl border border-[var(--separator)] bg-[var(--surface)]" aria-label="Loading solar conditions" />
    );
  }
  if (isError) {
    return (
      <section className="col-span-full rounded-xl border border-[var(--separator)] bg-[var(--surface)] p-5 text-sm text-[var(--text-muted)]" role="alert">
        Solar conditions are temporarily unavailable.
      </section>
    );
  }
  if (!data) {
    return (
      <section className="col-span-full overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
        <div className="flex items-start gap-3 p-5">
          <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-amber-500/10 text-amber-500"><Sun className="size-5" /></span>
          <div className="min-w-0">
            <h2 className="m-0 text-sm font-semibold">Sun & daylight</h2>
            <p className="mb-0 mt-1 text-[11px] leading-5 text-[var(--text-muted)]">
              Add <code className="rounded bg-[var(--surface-muted)] px-1 py-0.5">household.latitude</code> and <code className="rounded bg-[var(--surface-muted)] px-1 py-0.5">household.longitude</code> to <code className="rounded bg-[var(--surface-muted)] px-1 py-0.5">haven.toml</code>. Haven hot-reloads them and calculates every solar event locally.
            </p>
          </div>
        </div>
      </section>
    );
  }

  const above = data.state === "above_horizon";
  const x = 20 + (data.azimuth / 360) * 200;
  const y = 92 - Math.max(0, Math.min(90, data.elevation)) * 0.82;
  const Direction = data.rising ? ArrowUpRight : ArrowDownRight;
  const EventIcon = above ? Sunset : Sunrise;

  return (
    <section className="col-span-full overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <div className="grid gap-5 p-5 md:grid-cols-[minmax(0,1fr)_minmax(260px,.8fr)]">
        <div className="min-w-0">
          <div className="flex items-start justify-between gap-3">
            <div>
              <p className="m-0 text-[9px] font-bold uppercase tracking-[.1em] text-amber-500">Local solar clock</p>
              <h2 className="mb-1 mt-1 text-lg font-semibold tracking-tight">{above ? "Daylight is active" : "The sun is below the horizon"}</h2>
              <p className="m-0 flex items-center gap-1.5 text-[11px] text-[var(--text-muted)]"><EventIcon className="size-3.5" />{nextEventCopy(data)}</p>
            </div>
            <span className="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-amber-500/10 px-2.5 py-1 text-[10px] font-semibold text-amber-600 [[data-theme=dark]_&]:text-amber-400"><Direction className="size-3" />{data.rising ? "Rising" : "Setting"}</span>
          </div>
          <div className="relative mt-5 overflow-hidden rounded-lg bg-[var(--surface-muted)] px-3 pb-2 pt-3">
            <svg className="h-28 w-full" viewBox="0 0 240 108" role="img" aria-label={`Sun at ${data.elevation.toFixed(1)} degrees elevation and ${data.azimuth.toFixed(1)} degrees azimuth`}>
              <path d="M18 92 Q120 -2 222 92" fill="none" stroke="var(--separator-strong)" strokeDasharray="3 5" strokeWidth="1.5" />
              <line x1="10" y1="92" x2="230" y2="92" stroke="var(--separator-strong)" strokeWidth="1" />
              <circle cx={x} cy={y} r="8" fill="rgb(245 158 11 / .18)" />
              <circle cx={x} cy={y} r="4" fill="rgb(245 158 11)" />
            </svg>
            <div className="flex items-end justify-between border-t border-[var(--separator)] pt-2">
              <div><strong className="text-xl font-semibold tabular-nums">{data.elevation.toFixed(1)}°</strong><small className="ml-1 text-[9px] text-[var(--text-muted)]">elevation</small></div>
              <div className="text-right"><strong className="text-sm font-semibold tabular-nums">{data.azimuth.toFixed(1)}°</strong><small className="ml-1 text-[9px] text-[var(--text-muted)]">azimuth</small></div>
            </div>
          </div>
        </div>
        <div className="grid grid-cols-2 content-start gap-2">
          {eventLabels.map(([key, label]) => (
            <div className="rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 py-2.5" key={key}>
              <small className="block text-[9px] text-[var(--text-muted)]">{label}</small>
              <strong className="mt-1 block text-xs font-semibold tabular-nums">{eventTime(data[key])}</strong>
            </div>
          ))}
          <div className="col-span-2 mt-1 flex gap-2 rounded-lg bg-[color-mix(in_srgb,var(--accent)_7%,var(--surface))] p-3 text-[10px] leading-4 text-[var(--text-muted)]">
            <Clock3 className="mt-0.5 size-3.5 shrink-0 text-[var(--accent)]" />
            Daylight, shading, heating and security automations can use these live solar capabilities without a cloud lookup.
          </div>
        </div>
      </div>
    </section>
  );
}
