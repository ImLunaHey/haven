import { describe, expect, it } from "vitest";
import type { TflOverview } from "./types";
import { hasTflModeLines, setTflModeLines, TFL_MODES, tflModeForLine, tflOverviewForModes } from "./tflModes";

const overview: TflOverview = {
  generated_at: "2026-08-14T00:00:00Z",
  status: "connected",
  lines: [
    { id: "victoria", name: "Victoria", color: "#0098d4", severity: 10, status: "Good Service", reason: null, routes: [] },
    { id: "windrush", name: "Windrush", color: "#dc241f", severity: 10, status: "Good Service", reason: null, routes: [] },
    { id: "dlr", name: "DLR", color: "#00afad", severity: 10, status: "Good Service", reason: null, routes: [] },
  ],
  vehicles: [
    { id: "1", line_id: "victoria", line_name: "Victoria", color: "#0098d4", station_name: "Victoria", destination_name: "Brixton", current_location: "", latitude: 51.5, longitude: -0.1, time_to_station: 60, expected_arrival: null, position_basis: "prediction", route: [] },
    { id: "2", line_id: "windrush", line_name: "Windrush", color: "#dc241f", station_name: "Denmark Hill", destination_name: "Clapham Junction", current_location: "", latitude: 51.47, longitude: -0.09, time_to_station: 60, expected_arrival: null, position_basis: "prediction", route: [] },
    { id: "3", line_id: "dlr", line_name: "DLR", color: "#00afad", station_name: "Bank", destination_name: "Lewisham", current_location: "", latitude: 51.51, longitude: -0.08, time_to_station: 60, expected_arrival: null, position_basis: "prediction", route: [] },
  ],
};

describe("TfL modes", () => {
  it("classifies the current TfL rail line identifiers", () => {
    expect(tflModeForLine("victoria")).toBe("tube");
    expect(tflModeForLine("windrush")).toBe("overground");
    expect(tflModeForLine("elizabeth")).toBe("elizabeth");
    expect(tflModeForLine("unknown")).toBeUndefined();
  });

  it("filters lines and vehicles together", () => {
    const filtered = tflOverviewForModes(overview, new Set(["tube", "dlr"]));
    expect(filtered.lines.map((line) => line.id)).toEqual(["victoria", "dlr"]);
    expect(filtered.vehicles.map((vehicle) => vehicle.id)).toEqual(["1", "3"]);
  });

  it("toggles a whole mode without removing unrelated configured lines", () => {
    const tube = TFL_MODES[0];
    const enabled = setTflModeLines(["custom-line"], tube, true);
    expect(hasTflModeLines(enabled, tube)).toBe(true);
    expect(enabled).toContain("custom-line");
    expect(setTflModeLines(enabled, tube, false)).toEqual(["custom-line"]);
  });
});
