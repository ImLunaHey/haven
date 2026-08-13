import type { TflLineStatus, TflVehicle } from "./types";

type MappableVehicle = Pick<TflVehicle, "latitude" | "longitude" | "route">;

export type TflMapStation = {
  id: string;
  station_name: string;
  latitude: number;
  longitude: number;
  lines: Pick<TflLineStatus, "id" | "name" | "color" | "status" | "severity">[];
  arrivals: TflStationArrival[];
};

export type TflStationArrival = {
  vehicle_id: string;
  line_id: string;
  line_name: string;
  color: string;
  destination_name: string;
  platform_name: string;
  time_to_station: number;
  expected_arrival: string | null;
};

export function estimatedVehiclePosition(vehicle: MappableVehicle, generatedAt: string, now: number): [number, number] {
  const elapsed = Math.max(0, (now - new Date(generatedAt).getTime()) / 1000);
  let previous = { latitude: vehicle.latitude, longitude: vehicle.longitude, time_to_station: 0 };
  for (const stop of vehicle.route) {
    if (elapsed <= stop.time_to_station) {
      const span = Math.max(1, stop.time_to_station - previous.time_to_station);
      const fraction = Math.max(0, Math.min(1, (elapsed - previous.time_to_station) / span));
      return [
        previous.latitude + fraction * (stop.latitude - previous.latitude),
        previous.longitude + fraction * (stop.longitude - previous.longitude),
      ];
    }
    previous = stop;
  }
  return [previous.latitude, previous.longitude];
}

export function estimatedVehicleHeading(vehicle: MappableVehicle, generatedAt: string, now: number): number {
  const [latitude, longitude] = estimatedVehiclePosition(vehicle, generatedAt, now);
  const [nextLatitude, nextLongitude] = estimatedVehiclePosition(vehicle, generatedAt, now + 10_000);
  const north = nextLatitude - latitude;
  const east = (nextLongitude - longitude) * Math.cos(latitude * Math.PI / 180);
  if (Math.abs(north) + Math.abs(east) < 0.000001) return 0;
  return (Math.atan2(east, north) * 180 / Math.PI + 360) % 360;
}

export function tflMapStations(lines: TflLineStatus[], vehicles: TflVehicle[]): TflMapStation[] {
  const stations = new Map<string, TflMapStation>();
  for (const line of lines) {
    for (const route of line.routes) {
      for (const stop of route) {
        const station = stations.get(stop.station_id) ?? {
          id: stop.station_id,
          station_name: stop.station_name,
          latitude: stop.latitude,
          longitude: stop.longitude,
          lines: [],
          arrivals: [],
        };
        if (!station.lines.some((existing) => existing.id === line.id)) {
          station.lines.push({ id: line.id, name: line.name, color: line.color, status: line.status, severity: line.severity });
        }
        stations.set(stop.station_id, station);
      }
    }
  }
  const stationsByName = new Map(
    [...stations.values()].map((station) => [normalizeStationName(station.station_name), station]),
  );
  for (const vehicle of vehicles) {
    for (const stop of vehicle.route) {
      const station = stations.get(stop.station_id)
        ?? stationsByName.get(normalizeStationName(stop.station_name));
      if (!station || station.arrivals.some((arrival) => arrival.vehicle_id === vehicle.id && arrival.time_to_station === stop.time_to_station)) continue;
      station.arrivals.push({
        vehicle_id: vehicle.id,
        line_id: vehicle.line_id,
        line_name: vehicle.line_name,
        color: vehicle.color,
        destination_name: vehicle.destination_name,
        platform_name: stop.platform_name,
        time_to_station: stop.time_to_station,
        expected_arrival: stop.expected_arrival,
      });
    }
  }
  for (const station of stations.values()) station.arrivals.sort((a, b) => a.time_to_station - b.time_to_station);
  return [...stations.values()].sort((a, b) => a.station_name.localeCompare(b.station_name));
}

function normalizeStationName(value: string) {
  return value.replace(/ (Underground )?Station$/i, "").trim().toLocaleLowerCase();
}
