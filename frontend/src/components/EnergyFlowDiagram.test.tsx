import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { EnergyOverview } from "../types";
import EnergyFlowDiagram from "./EnergyFlowDiagram";

const overview: EnergyOverview = {
  generated_at: "2026-08-09T12:00:00Z",
  home_consumption_w: 450,
  measured_consumption_w: 430,
  estimated_consumption_w: 20,
  solar_generation_w: 1200,
  grid_import_w: 0,
  grid_export_w: 350,
  grid_power_calculated: false,
  battery_power_w: -400,
  battery_charge_percent: 72,
  energy_today_kwh: 5.4,
  self_sufficiency_percent: 100,
  sources: [], devices: [], rooms: [],
};

describe("EnergyFlowDiagram", () => {
  it("describes export and battery charging directions", () => {
    render(<EnergyFlowDiagram energy={overview} />);
    expect(screen.getByRole("region", { name: "Live energy flow" })).toBeInTheDocument();
    expect(screen.getByText("Exporting")).toBeInTheDocument();
    expect(screen.getByText("Charging")).toBeInTheDocument();
    expect(screen.getByText("72%")).toBeInTheDocument();
  });
});
