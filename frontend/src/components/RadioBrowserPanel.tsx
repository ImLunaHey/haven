import { LocateFixed, Radio, Search, Signal, TriangleAlert } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import type { FormEvent } from "react";
import type { RadioStationFilter } from "../types";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import { usePlayRadioStation } from "../queries/usePlayRadioStation";
import { useRadioFacetsQuery } from "../queries/useRadioFacetsQuery";
import { useRadioStationsQuery } from "../queries/useRadioStationsQuery";
import RadioStationCard from "./RadioStationCard";

export default function RadioBrowserPanel() {
  const [filter, setFilter] = useState<RadioStationFilter>({});
  const [search, setSearch] = useState("");
  const [rendererId, setRendererId] = useState("");
  const [startingId, setStartingId] = useState<string>();
  const stations = useRadioStationsQuery({ ...filter, limit: 24 });
  const facets = useRadioFacetsQuery();
  const shell = useHomeShellQuery();
  const play = usePlayRadioStation();
  const renderers = useMemo(
    () => shell.data?.home.rooms.flatMap((room) => room.devices).filter((device) =>
      device.available
      && device.capabilities.some((capability) => capability.kind === "media_source" && capability.writable)
      && device.capabilities.some((capability) => capability.kind === "media_state" && capability.writable),
    ) ?? [],
    [shell.data],
  );
  useEffect(() => {
    if (!rendererId && renderers[0]) setRendererId(renderers[0].id);
  }, [rendererId, renderers]);
  const renderer = renderers.find((device) => device.id === rendererId);

  const submitSearch = (event: FormEvent) => {
    event.preventDefault();
    const query = search.trim();
    setFilter(query ? { query } : {});
  };
  const start = (stationId: string) => {
    const source = renderer?.capabilities.find((capability) => capability.kind === "media_source");
    const playback = renderer?.capabilities.find((capability) => capability.kind === "media_state");
    if (!renderer || !source || !playback) return;
    setStartingId(stationId);
    play.mutate(
      {
        stationId,
        deviceId: renderer.id,
        sourceCapabilityId: source.id,
        playbackCapabilityId: playback.id,
      },
      { onSettled: () => setStartingId(undefined) },
    );
  };

  return (
    <section className="mt-3">
      <div className="overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
        <div className="grid gap-3 border-b border-[var(--separator)] p-4 md:grid-cols-[minmax(0,1fr)_220px]">
          <form className="flex min-w-0 items-center gap-2 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3" onSubmit={submitSearch}>
            <Search className="size-4 shrink-0 text-[var(--text-muted)]" />
            <input aria-label="Search radio stations" className="min-w-0 flex-1 border-0 bg-transparent py-3 text-xs outline-none" onChange={(event) => setSearch(event.target.value)} placeholder="Station, city or genre" value={search} />
            <button className="rounded-sm bg-[var(--accent)] px-3 py-1.5 text-[9px] font-semibold text-white" type="submit">Search</button>
          </form>
          <label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Play on<select aria-label="Radio target renderer" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2 text-[10px] text-[var(--text)]" onChange={(event) => setRendererId(event.target.value)} value={rendererId}><option value="">Choose a renderer</option>{renderers.map((device) => <option key={device.id} value={device.id}>{device.name}</option>)}</select></label>
        </div>
        <div className="flex min-w-0 gap-1.5 overflow-x-auto px-4 py-3">
          <button aria-pressed={Object.keys(filter).length === 0} className={`shrink-0 rounded-full px-3 py-1.5 text-[9px] font-medium ${Object.keys(filter).length === 0 ? "bg-[var(--accent)] text-white" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`} onClick={() => setFilter({})} type="button"><Radio className="mr-1 inline size-3" />Popular</button>
          <button aria-pressed={filter.local === true} className={`shrink-0 rounded-full px-3 py-1.5 text-[9px] font-medium ${filter.local ? "bg-[var(--accent)] text-white" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`} onClick={() => setFilter({ local: true })} type="button"><LocateFixed className="mr-1 inline size-3" />Near me</button>
          {facets.data?.tags.slice(0, 8).map((tag) => <button aria-pressed={filter.tag === tag.value} className={`shrink-0 rounded-full px-3 py-1.5 text-[9px] font-medium ${filter.tag === tag.value ? "bg-[var(--accent)] text-white" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`} key={tag.value} onClick={() => setFilter({ tag: tag.value })} type="button">{tag.label}</button>)}
        </div>
        <div className="grid grid-cols-2 gap-2 border-t border-[var(--separator)] p-3 max-sm:grid-cols-1">
          <label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Country<select aria-label="Browse radio by country" className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2 text-[10px] text-[var(--text)]" onChange={(event) => event.target.value && setFilter({ country: event.target.value })} value={filter.country ?? ""}><option value="">Choose a country</option>{facets.data?.countries.map((country) => <option key={country.value} value={country.value}>{country.label} · {country.station_count.toLocaleString()}</option>)}</select></label>
          <label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Language<select aria-label="Browse radio by language" className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2 text-[10px] text-[var(--text)]" onChange={(event) => event.target.value && setFilter({ language: event.target.value })} value={filter.language ?? ""}><option value="">Choose a language</option>{facets.data?.languages.map((language) => <option key={language.value} value={language.value}>{language.label} · {language.station_count.toLocaleString()}</option>)}</select></label>
        </div>
      </div>
      {!renderer && <p className="mt-3 flex items-center gap-1.5 rounded-lg bg-[color-mix(in_srgb,var(--warning)_8%,var(--surface))] p-3 text-[10px] text-[var(--text-muted)]"><Signal className="size-3.5 text-[var(--warning)]" />Claim a Cast or DLNA renderer to play stations around the home.</p>}
      {stations.isPending ? <div className="flex min-h-48 items-center justify-center gap-2 text-xs text-[var(--text-muted)]"><Radio className="size-4 animate-pulse" />Tuning the directory…</div> : stations.isError ? <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6"><TriangleAlert /><h2>{filter.local ? "Location is not configured" : "Radio directory unavailable"}</h2><p>{filter.local ? "Add household coordinates to haven.toml; changes hot-reload automatically." : "Haven will retry through TanStack Query without a manual refresh."}</p></div> : stations.data.length ? <div className="mt-3 grid grid-cols-4 gap-3 max-xl:grid-cols-3 max-md:grid-cols-2">{stations.data.map((station) => <RadioStationCard canPlay={Boolean(renderer)} key={station.id} onPlay={() => start(station.id)} starting={startingId === station.id} station={station} />)}</div> : <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6"><Search /><h2>No stations found</h2><p>Try another station, genre, country or language.</p></div>}
      {play.isError && <p className="mt-3 rounded-lg bg-[var(--danger-soft)] p-3 text-[10px] text-[var(--danger)]" role="alert">The station changed or the renderer could not start its stream.</p>}
    </section>
  );
}
