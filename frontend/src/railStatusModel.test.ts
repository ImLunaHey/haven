import { expect, it } from "vitest";
import type { RailOverview } from "./types";
import { railProviderActivity } from "./railStatusModel";

const network = (status: string, trains: number): RailOverview => ({
  provider_id: "eurostar",
  provider_name: "Eurostar",
  attribution_url: "https://example.com",
  generated_at: "2026-08-14T00:00:00Z",
  status,
  vehicles: Array.from({ length: trains }, (_, index) => ({
    id: String(index), route_id: "route", route_name: "ES", color: "#123456", station_name: "London", destination_name: "Paris", latitude: 51.5, longitude: -0.1, time_to_station: 60, expected_arrival: null, position_basis: "timetable", route: [],
  })),
});

it("distinguishes an idle connected feed from an unavailable feed", () => {
  expect(railProviderActivity(network("connected", 0))).toEqual({ status: "Feed connected", detail: "No active trains at this time" });
  expect(railProviderActivity(network("error", 0))).toEqual({ status: "Feed error", detail: "No current train data" });
  expect(railProviderActivity(network("connected", 2))).toEqual({ status: "Feed connected", detail: "2 active train estimates" });
});
