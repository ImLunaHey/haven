import { Marker, Polyline, Popup, Tooltip, useMapEvents } from "react-leaflet";
import { useEffect, useMemo, useState } from "react";
import type { RailOverview, RailVehicle } from "../types";
import { estimatedVehicleHeading, estimatedVehiclePosition } from "../worldMapModel";
import { stationIcon, trainIcon } from "../worldMapIcons";

const railClockFormatter = new Intl.DateTimeFormat("en-GB", { hour: "2-digit", minute: "2-digit" });

type Station = {
  key: string;
  name: string;
  latitude: number;
  longitude: number;
  providers: string[];
  colors: string[];
  arrivals: Arrival[];
};

type Arrival = {
  provider: string;
  train: RailVehicle;
  expectedAt: number;
  platform: string;
};

export default function EuropeanRailLayer({ networks, zoom }: { networks: RailOverview[]; zoom: number }) {
  const [now, setNow] = useState(Date.now());
  const [moving, setMoving] = useState(false);
  useMapEvents({
    movestart: () => setMoving(true),
    moveend: () => { setMoving(false); setNow(Date.now()); },
  });
  useEffect(() => {
    if (moving || zoom < 5) return;
    const timer = window.setInterval(() => setNow(Date.now()), 2_000);
    return () => window.clearInterval(timer);
  }, [moving, zoom]);
  const visibleNetworks = useMemo(() => networks.filter((network) => zoom >= (network.provider_id === "sncf" ? 6 : 4)), [networks, zoom]);
  const routes = useMemo(() => uniqueRoutes(visibleNetworks), [visibleNetworks]);
  const stations = useMemo(() => railStations(visibleNetworks), [visibleNetworks]);
  if (moving) return null;
  return <>
    {routes.map((route) => <Polyline interactive={false} key={route.key} pathOptions={{ color: route.color, opacity: 0.68, weight: 3 }} positions={route.positions} />)}
    {zoom >= 8 && stations.map((station) => <Marker alt={`${station.name} station`} icon={stationIcon(station.colors)} key={station.key} position={[station.latitude, station.longitude]} title={`${station.name} station`}><Tooltip direction="top" offset={[0, -8]}>{station.name}</Tooltip><Popup maxWidth={340} minWidth={280}><div className="text-xs"><b className="block text-sm">{station.name}</b><span className="mt-1 block text-[9px] text-slate-500">{station.providers.join(" · ")}</span><div className="mt-3 border-t border-slate-200 pt-3"><b className="text-[10px] uppercase tracking-wide text-slate-500">Next trains</b><div className="mt-2 grid gap-1">{station.arrivals.filter((arrival) => arrival.expectedAt >= now - 30_000).slice(0, 8).map((arrival) => <div className="grid grid-cols-[8px_minmax(0,1fr)_auto] items-center gap-2 rounded-md bg-slate-100 px-2 py-1.5" key={`${arrival.provider}:${arrival.train.id}:${arrival.expectedAt}`}><span className="size-2 rounded-full" style={{ backgroundColor: arrival.train.color }} /><span className="min-w-0"><b className="block truncate">{arrival.train.route_name} to {arrival.train.destination_name}</b>{arrival.platform && <small className="block truncate text-[9px] text-slate-500">{arrival.platform}</small>}</span><span className="text-right"><b className="block text-blue-700">{minutesUntil(arrival.expectedAt, now)}</b><small className="text-[9px] text-slate-500">{clockTime(arrival.expectedAt)}</small></span></div>)}</div></div></div></Popup></Marker>)}
    {zoom >= 5 && visibleNetworks.flatMap((network) => network.vehicles.map((train) => {
      const position = estimatedVehiclePosition(train, network.generated_at, now);
      const heading = estimatedVehicleHeading(train, network.generated_at, now);
      const label = `${network.provider_name} train ${train.id}`;
      return <Marker alt={label} icon={trainIcon(train.color, heading)} key={`${network.provider_id}:${train.id}`} position={position} title={label}><Popup><div className="min-w-48 text-xs"><b className="block text-sm">{label}</b><span className="mt-1 block text-slate-600">Towards {train.destination_name}</span><span className="mt-1 block text-slate-600">Next: {train.station_name} · {minutesUntil(new Date(train.expected_arrival ?? network.generated_at).getTime(), now)}</span><span className="mt-2 block text-slate-500">Estimated from {train.position_basis}</span></div></Popup></Marker>;
    }))}
  </>;
}

function uniqueRoutes(networks: RailOverview[]) {
  const routes = new Map<string, { key: string; color: string; positions: [number, number][] }>();
  for (const network of networks) for (const train of network.vehicles) {
    const positions = train.route.map((stop) => [stop.latitude, stop.longitude] as [number, number]);
    const signature = `${network.provider_id}:${train.route_id}:${positions.map(([lat, lon]) => `${lat.toFixed(3)},${lon.toFixed(3)}`).join(";")}`;
    if (positions.length >= 2 && !routes.has(signature)) routes.set(signature, { key: signature, color: train.color, positions });
  }
  return [...routes.values()];
}

function railStations(networks: RailOverview[]): Station[] {
  const stations = new Map<string, Station>();
  for (const network of networks) for (const train of network.vehicles) for (const stop of train.route) {
    const key = `${stop.station_name.toLocaleLowerCase()}:${stop.latitude.toFixed(4)}:${stop.longitude.toFixed(4)}`;
    const station = stations.get(key) ?? { key, name: stop.station_name, latitude: stop.latitude, longitude: stop.longitude, providers: [], colors: [], arrivals: [] };
    if (!station.providers.includes(network.provider_name)) station.providers.push(network.provider_name);
    if (!station.colors.includes(train.color)) station.colors.push(train.color);
    const expectedAt = new Date(stop.expected_arrival ?? network.generated_at).getTime();
    if (!station.arrivals.some((arrival) => arrival.provider === network.provider_id && arrival.train.id === train.id && arrival.expectedAt === expectedAt)) station.arrivals.push({ provider: network.provider_id, train, expectedAt, platform: stop.platform_name });
    stations.set(key, station);
  }
  for (const station of stations.values()) station.arrivals.sort((a, b) => a.expectedAt - b.expectedAt);
  return [...stations.values()];
}

function minutesUntil(expectedAt: number, now: number) {
  const seconds = Math.max(0, Math.round((expectedAt - now) / 1_000));
  return seconds <= 30 ? "Due" : `${Math.ceil(seconds / 60)} min`;
}

function clockTime(expectedAt: number) {
  return railClockFormatter.format(expectedAt);
}
