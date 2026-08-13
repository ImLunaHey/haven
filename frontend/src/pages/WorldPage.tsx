import "leaflet/dist/leaflet.css";
import "maplibre-gl/dist/maplibre-gl.css";
import "@maplibre/maplibre-gl-leaflet";

import * as L from "leaflet";
import { CircleMarker, MapContainer, Marker, Polyline, Popup, Tooltip, useMap, useMapEvents } from "react-leaflet";
import { AlertTriangle, Globe2, Layers3, LocateFixed, TrainFront } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useWorldQuery } from "../queries/useWorldQuery";
import type { TflOverview, WorldEvent } from "../types";
import { estimatedVehicleHeading, estimatedVehiclePosition, tflMapStations } from "../worldMapModel";

type View = "world" | "london";

const viewSettings: Record<View, { center: [number, number]; zoom: number }> = {
  world: { center: [20, 0], zoom: 2 },
  london: { center: [51.505, -0.09], zoom: 11 },
};

const openFreeMapAttribution = '<a href="https://openfreemap.org/">OpenFreeMap</a> <a href="https://www.openmaptiles.org/">© OpenMapTiles</a> Data from <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>';

function OpenFreeMapLayer() {
  const map = useMap();
  useEffect(() => {
    const layer = L.maplibreGL({
      attributionControl: false,
      style: "https://tiles.openfreemap.org/styles/liberty",
    }).addTo(map);
    map.attributionControl.addAttribution(openFreeMapAttribution);
    return () => {
      map.attributionControl.removeAttribution(openFreeMapAttribution);
      layer.remove();
    };
  }, [map]);
  return null;
}

function MapViewport({ view }: { view: View }) {
  const map = useMap();
  useEffect(() => {
    const target = viewSettings[view];
    map.flyTo(target.center, target.zoom, { duration: 0.7 });
  }, [map, view]);
  return null;
}

function MapZoomObserver({ onZoom }: { onZoom: (zoom: number) => void }) {
  const map = useMapEvents({ zoomend: () => onZoom(map.getZoom()) });
  useEffect(() => onZoom(map.getZoom()), [map, onZoom]);
  return null;
}

function eventColor(severity: string) {
  switch (severity.toLowerCase()) {
    case "red": return "#ef4444";
    case "orange": return "#f97316";
    case "yellow": return "#eab308";
    case "green": return "#22c55e";
    default: return "#64748b";
  }
}

const trainIconCache = new Map<string, L.DivIcon>();
const stationIconCache = new Map<string, L.DivIcon>();

function trainIcon(color: string, heading: number) {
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

function stationIcon(colors: string[]) {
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

function relativeTime(value: string) {
  const seconds = Math.round((Date.now() - new Date(value).getTime()) / 1000);
  if (seconds < 5) return "just now";
  if (seconds < 60) return `${seconds}s ago`;
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m ago`;
  return `${Math.floor(seconds / 3600)}h ago`;
}

function EventPopup({ event }: { event: WorldEvent }) {
  return <div className="min-w-48 text-xs"><b className="block text-sm">{event.title}</b><span className="mt-1 block text-slate-600">{event.detail}</span><span className="mt-2 block capitalize text-slate-500">{event.kind} · {event.severity}</span></div>;
}

function stationDisplayName(value: string) {
  return value.replace(/ (Underground )?Station$/i, "");
}

function arrivalTiming(timeToStation: number, expectedArrival: string | null, generatedAt: string, now: number) {
  const generatedAtMs = new Date(generatedAt).getTime();
  const expectedAtMs = expectedArrival ? new Date(expectedArrival).getTime() : generatedAtMs + timeToStation * 1000;
  const remainingSeconds = Math.max(0, Math.round((expectedAtMs - now) / 1000));
  const due = remainingSeconds <= 30 ? "Due" : `${Math.ceil(remainingSeconds / 60)} min`;
  const clock = new Intl.DateTimeFormat("en-GB", { hour: "2-digit", minute: "2-digit" }).format(expectedAtMs);
  return { due, clock, expectedAtMs };
}

function TflTrainMarkers({ transport }: { transport: TflOverview }) {
  const [now, setNow] = useState(Date.now());
  const [mapIsMoving, setMapIsMoving] = useState(false);
  useMapEvents({
    movestart: () => setMapIsMoving(true),
    moveend: () => {
      setMapIsMoving(false);
      setNow(Date.now());
    },
  });
  useEffect(() => {
    if (mapIsMoving) return;
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, [mapIsMoving]);
  return <>{transport.vehicles.map((train) => {
    const position = estimatedVehiclePosition(train, transport.generated_at, now);
    const heading = estimatedVehicleHeading(train, transport.generated_at, now);
    const label = `${train.line_name} train ${train.id}`;
    return <Marker alt={label} icon={trainIcon(train.color, heading)} key={`${train.line_id}:${train.id}`} position={position} title={label}><Popup><div className="min-w-48 text-xs"><b className="block text-sm">{label}</b><span className="mt-1 block text-slate-600">Towards {train.destination_name}</span><span className="mt-1 block text-slate-600">Next: {train.station_name} in {Math.max(0, Math.ceil((train.time_to_station - (now - new Date(transport.generated_at).getTime()) / 1000) / 60))} min</span><span className="mt-2 block text-slate-500">Estimated from {train.position_basis}</span></div></Popup></Marker>;
  })}</>;
}

export default function WorldPage() {
  const query = useWorldQuery();
  const [view, setView] = useState<View>("world");
  const [showEvents, setShowEvents] = useState(true);
  const [showTrains, setShowTrains] = useState(true);
  const [mapZoom, setMapZoom] = useState(viewSettings.world.zoom);
  const data = query.data;
  const trains = data?.transport?.vehicles ?? [];
  const stations = useMemo(() => data?.transport ? tflMapStations(data.transport.lines, data.transport.vehicles) : [], [data?.transport]);
  const disruptions = useMemo(() => data?.transport?.lines.filter((line) => line.severity < 10) ?? [], [data]);
  const showTflLayer = showTrains && mapZoom >= 8;
  const stationNow = Date.now();

  if (query.isPending) return <div className="loading" aria-label="Loading world map"><span /><span /><span /></div>;
  if (query.isError || !data) return <div className="empty"><Globe2 /><h2>World view is unavailable</h2><p>{query.error instanceof Error ? query.error.message : "Haven could not load the world view."}</p><button className="primary" onClick={() => void query.refetch()}>Try again</button></div>;

  return <div className="page grid gap-4">
    <header className="flex items-start justify-between gap-4 max-sm:flex-col">
      <div><span className="eyebrow">Beyond your rooms</span><h1 className="m-0 mt-1">World</h1><p className="m-0 mt-1 text-xs text-[var(--text-muted)]">Live global events and transport, in one geographic view.</p></div>
      <div className="flex rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-1" aria-label="Map area"><button className={view === "world" ? "primary" : "button"} onClick={() => setView("world")} type="button"><Globe2 className="size-3.5" />World</button><button className={view === "london" ? "primary" : "button"} onClick={() => setView("london")} type="button"><LocateFixed className="size-3.5" />London</button></div>
    </header>

    <section className="panel overflow-hidden p-0!">
      <div className="flex flex-wrap items-center gap-3 border-b border-[var(--separator)] px-4 py-3 text-[10px]">
        <span className="flex items-center gap-1.5 font-semibold"><Layers3 className="size-3.5 text-[var(--accent)]" />Layers</span>
        <label className="flex cursor-pointer items-center gap-2"><input checked={showEvents} onChange={(event) => setShowEvents(event.target.checked)} type="checkbox" />Events <span className="text-[var(--text-muted)]">{data.events.length}</span></label>
        <label className="flex cursor-pointer items-center gap-2"><input checked={showTrains} disabled={!data.transport} onChange={(event) => setShowTrains(event.target.checked)} type="checkbox" />TfL network <span className="text-[var(--text-muted)]">{mapZoom < 8 ? "zoom into London" : `${trains.length} trains · ${stations.length} stations`}</span></label>
        <span className="ml-auto text-[var(--text-muted)]">Updated {relativeTime(data.generated_at)}</span>
      </div>
      <MapContainer center={viewSettings.world.center} className="h-[min(62vh,620px)] min-h-100 w-full bg-slate-200" minZoom={2} scrollWheelZoom zoom={viewSettings.world.zoom} worldCopyJump>
        <MapViewport view={view} />
        <MapZoomObserver onZoom={setMapZoom} />
        <OpenFreeMapLayer />
        {showTflLayer && data.transport && data.transport.lines.flatMap((line) => line.routes.flatMap((route, routeIndex) => {
          const positions = route.map((stop) => [stop.latitude, stop.longitude] as [number, number]);
          return [
            <Polyline interactive={false} key={`${line.id}:${routeIndex}:outline`} pathOptions={{ color: "#fff", opacity: 0.78, weight: 7 }} positions={positions} />,
            <Polyline interactive={false} key={`${line.id}:${routeIndex}:line`} pathOptions={{ color: line.color, opacity: 0.9, weight: 4 }} positions={positions} />,
          ];
        }))}
        {showTflLayer && data.transport && stations.map((station) => {
          const arrivals = station.arrivals
            .map((arrival) => ({ ...arrival, timing: arrivalTiming(arrival.time_to_station, arrival.expected_arrival, data.transport!.generated_at, stationNow) }))
            .filter((arrival) => arrival.timing.expectedAtMs >= stationNow - 30_000)
            .sort((a, b) => a.timing.expectedAtMs - b.timing.expectedAtMs)
            .slice(0, 8);
          const name = stationDisplayName(station.station_name);
          return <Marker alt={`${name} station`} icon={stationIcon(station.lines.map((line) => line.color))} key={station.id} position={[station.latitude, station.longitude]} title={`${name} station`}><Tooltip direction="top" offset={[0, -8]}>{name}</Tooltip><Popup maxWidth={340} minWidth={280}><div className="text-xs"><b className="block text-sm">{name}</b><span className="mt-1 block text-[9px] text-slate-500">TfL stop {station.id}</span><div className="mt-3 flex flex-wrap gap-x-3 gap-y-1.5">{station.lines.map((line) => <div className="flex items-center gap-1.5" key={line.id}><span className="size-2 rounded-full" style={{ backgroundColor: line.color }} /><b>{line.name}</b><span className={line.severity < 10 ? "text-amber-700" : "text-slate-500"}>{line.status}</span></div>)}</div><div className="mt-4 border-t border-slate-200 pt-3"><b className="text-[10px] uppercase tracking-wide text-slate-500">Next arrivals</b>{arrivals.length ? <div className="mt-2 grid gap-1">{arrivals.map((arrival) => <div className="grid grid-cols-[8px_minmax(0,1fr)_auto] items-center gap-2 rounded-md bg-slate-100 px-2 py-1.5" key={`${arrival.line_id}:${arrival.vehicle_id}:${arrival.time_to_station}`}><span className="size-2 rounded-full" style={{ backgroundColor: arrival.color }} /><span className="min-w-0"><b className="block truncate">{arrival.line_name} to {arrival.destination_name || "destination unknown"}</b>{arrival.platform_name && <small className="block truncate text-[9px] text-slate-500">{arrival.platform_name}</small>}</span><span className="text-right"><b className="block text-blue-700">{arrival.timing.due}</b><small className="text-[9px] text-slate-500">{arrival.timing.clock}</small></span></div>)}</div> : <span className="mt-2 block text-slate-500">No live arrivals currently reported.</span>}</div></div></Popup></Marker>;
        })}
        {showEvents && data.events.map((event) => <CircleMarker center={[event.latitude, event.longitude]} fillColor={eventColor(event.severity)} fillOpacity={0.9} key={event.id} pathOptions={{ color: "#fff", weight: 2 }} radius={9}><Popup><EventPopup event={event} /></Popup></CircleMarker>)}
        {showTflLayer && data.transport && <TflTrainMarkers transport={data.transport} />}
      </MapContainer>
    </section>

    <div className="grid grid-cols-[minmax(0,1.35fr)_minmax(260px,.65fr)] gap-4 max-lg:grid-cols-1">
      <section className="panel"><div className="flex items-center justify-between gap-3"><div><span className="eyebrow">Global awareness</span><h2 className="m-0 mt-1 text-base">Current events</h2></div><AlertTriangle className="size-5 text-[var(--warning)]" /></div>{data.events.length ? <div className="mt-4 grid gap-2">{data.events.map((event) => <button className="flex items-center gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3 text-left" key={event.id} onClick={() => setView("world")} type="button"><span className="size-2.5 shrink-0 rounded-full" style={{ backgroundColor: eventColor(event.severity) }} /><span className="min-w-0 flex-1"><b className="block truncate text-xs">{event.title}</b><small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">{event.detail} · {relativeTime(event.updated_at)}</small></span><span className="text-[8px] uppercase tracking-wide text-[var(--text-muted)]">{event.severity}</span></button>)}</div> : <p className="mt-4 text-xs text-[var(--text-muted)]">No mapped events are currently available. Enable GDACS or USGS Earthquakes in Settings to populate this layer.</p>}</section>

      <section className="panel"><div className="flex items-center justify-between gap-3"><div><span className="eyebrow">London</span><h2 className="m-0 mt-1 text-base">TfL rail</h2></div><TrainFront className="size-5 text-[var(--accent)]" /></div>{data.transport ? <><div className="mt-4 grid grid-cols-3 gap-2"><div className="rounded-lg bg-[var(--surface-muted)] p-3"><b className="block text-lg">{trains.length}</b><small className="text-[8px] text-[var(--text-muted)]">estimated trains</small></div><div className="rounded-lg bg-[var(--surface-muted)] p-3"><b className="block text-lg">{data.transport.lines.length}</b><small className="text-[8px] text-[var(--text-muted)]">lines</small></div><div className="rounded-lg bg-[var(--surface-muted)] p-3"><b className="block text-lg">{disruptions.length}</b><small className="text-[8px] text-[var(--text-muted)]">disrupted</small></div></div><div className="mt-3 grid gap-1.5">{data.transport.lines.map((line) => <div className="flex items-center gap-2 text-[10px]" key={line.id}><span className="h-1.5 w-6 rounded-full" style={{ backgroundColor: line.color }} /><b className="min-w-24">{line.name}</b><span className={line.severity < 10 ? "text-[var(--warning)]" : "text-[var(--text-muted)]"}>{line.status}</span></div>)}</div><p className="m-0 mt-4 text-[9px] leading-relaxed text-[var(--text-muted)]">Train markers are continuously interpolated from TfL arrival predictions and reported locations. They are estimates, not GPS positions. <a href="https://tfl.gov.uk/info-for/open-data-users/" rel="noreferrer" target="_blank">Data provided by Transport for London.</a></p></> : <p className="mt-4 text-xs text-[var(--text-muted)]">Enable Transport for London in Settings to add live rail estimates.</p>}</section>
    </div>
  </div>;
}
