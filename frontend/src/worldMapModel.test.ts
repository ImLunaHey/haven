import { describe, expect, it } from "vitest";
import type { TflVehicle } from "./types";
import { estimatedVehicleHeading, estimatedVehiclePosition, tflMapStations } from "./worldMapModel";

const train: TflVehicle = {
  id: "201",
  line_id: "victoria",
  line_name: "Victoria",
  color: "#0098D4",
  station_name: "Oxford Circus",
  destination_name: "Walthamstow Central",
  current_location: "Between Green Park and Oxford Circus",
  latitude: 51.5,
  longitude: -0.15,
  time_to_station: 60,
  expected_arrival: null,
  position_basis: "between stations",
  route: [
    { station_id: "940GZZLUOXC", station_name: "Oxford Circus", latitude: 51.51, longitude: -0.14, time_to_station: 60, expected_arrival: "2026-08-13T12:01:00Z", platform_name: "Northbound - Platform 3" },
    { station_id: "940GZZLUWRR", station_name: "Warren Street", latitude: 51.52, longitude: -0.13, time_to_station: 180, expected_arrival: "2026-08-13T12:03:00Z", platform_name: "Northbound - Platform 1" },
  ],
};

describe("estimatedVehiclePosition", () => {
  it("interpolates continuously between the reported estimate and future stops", () => {
    const generated = "2026-08-13T12:00:00Z";
    const halfwayToOxfordCircus = estimatedVehiclePosition(train, generated, Date.parse("2026-08-13T12:00:30Z"));
    const halfwayToWarrenStreet = estimatedVehiclePosition(train, generated, Date.parse("2026-08-13T12:02:00Z"));
    const afterLastPrediction = estimatedVehiclePosition(train, generated, Date.parse("2026-08-13T12:04:00Z"));
    expect(halfwayToOxfordCircus[0]).toBeCloseTo(51.505);
    expect(halfwayToOxfordCircus[1]).toBeCloseTo(-0.145);
    expect(halfwayToWarrenStreet[0]).toBeCloseTo(51.515);
    expect(halfwayToWarrenStreet[1]).toBeCloseTo(-0.135);
    expect(afterLastPrediction[0]).toBeCloseTo(51.52);
    expect(afterLastPrediction[1]).toBeCloseTo(-0.13);
    expect(estimatedVehicleHeading(train, generated, Date.parse("2026-08-13T12:00:30Z"))).toBeGreaterThan(0);
    expect(estimatedVehicleHeading(train, generated, Date.parse("2026-08-13T12:04:00Z"))).toBe(0);
  });

  it("builds selectable stations with line and approaching-train context", () => {
    const stations = tflMapStations([{
      id: "victoria",
      name: "Victoria",
      color: "#0098D4",
      severity: 10,
      status: "Good Service",
      reason: null,
      routes: [[
        { station_id: "940GZZLUGPK", station_name: "Green Park Underground Station", latitude: 51.5067, longitude: -0.1428 },
        { station_id: "940GZZLUOXC", station_name: "Oxford Circus Underground Station", latitude: 51.5152, longitude: -0.1419 },
      ]],
    }], [train]);
    expect(stations).toHaveLength(2);
    expect(stations[1]).toMatchObject({ id: "940GZZLUOXC" });
    expect(stations[1].lines[0]).toMatchObject({ name: "Victoria", status: "Good Service" });
    expect(stations[1].arrivals[0]).toMatchObject({ destination_name: "Walthamstow Central", time_to_station: 60, platform_name: "Northbound - Platform 3" });
  });
});
