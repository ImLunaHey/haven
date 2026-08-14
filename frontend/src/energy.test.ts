import { describe, expect, it } from "vitest";
import {
  ELECTRICITY_PRICE_CAP,
  cumulativeEnergyCostPoints,
  effectiveElectricityTariff,
  forecastValuesWithRecordedHandoff,
  formatEnergy,
  formatEnergyCost,
  formatPower,
  recordedEnergyPower,
} from "./energy";

describe("energy formatting", () => {
  it("uses watts for small loads and kilowatts for large loads", () => {
    expect(formatPower(72)).toBe("72 W");
    expect(formatPower(1420)).toBe("1.42 kW");
  });

  it("formats daily energy consistently", () => {
    expect(formatEnergy(4.823)).toBe("4.82 kWh");
  });

  it("calculates cost from a pence per kWh tariff", () => {
    expect(formatEnergyCost(4.823, 24.5)).toBe("£1.18");
  });

  it("uses the complete electricity price cap when no rate is configured", () => {
    const tariff = effectiveElectricityTariff(null);
    expect(tariff).toMatchObject({
      unitRatePencePerKwh: 26.11,
      standingChargePencePerDay: 57.19,
      isPriceCapFallback: true,
    });
    expect(formatEnergyCost(
      4.823,
      tariff.unitRatePencePerKwh,
      tariff.standingChargePencePerDay,
    )).toBe("£1.83");
    expect(ELECTRICITY_PRICE_CAP.period).toBe("Jul–Sep 2026");
  });

  it("prefers a configured rate and does not invent a standing charge", () => {
    expect(effectiveElectricityTariff(19.5)).toEqual({
      unitRatePencePerKwh: 19.5,
      standingChargePencePerDay: 0,
      isPriceCapFallback: false,
    });
  });

  it("builds a cumulative hourly cost forecast including a pro-rated standing charge", () => {
    const points = cumulativeEnergyCostPoints([
      { timestamp: "2026-08-12T11:00:00Z", power_w: 1_000 },
      { timestamp: "2026-08-12T12:00:00Z", power_w: 2_000 },
    ], 25, 48);
    expect(points[0].cumulative_cost_gbp).toBeCloseTo(0.27);
    expect(points[1].cumulative_cost_gbp).toBeCloseTo(0.79);
  });

  it("accounts for the duration of sampled long-range forecast points", () => {
    const points = cumulativeEnergyCostPoints([
      { timestamp: "2026-08-12T14:00:00Z", power_w: 1_000, duration_hours: 4 },
      { timestamp: "2026-08-12T18:00:00Z", power_w: 500, duration_hours: 4 },
    ], 25, 48);
    expect(points[0].cumulative_cost_gbp).toBeCloseTo(1.08);
    expect(points[1].cumulative_cost_gbp).toBeCloseTo(1.66);
  });

  it("keeps recorded and estimated costs separate while preserving the total", () => {
    const points = cumulativeEnergyCostPoints([
      { timestamp: "2026-08-12T10:00:00Z", power_w: 800, measured_power_w: 800, estimated_power_w: null },
      { timestamp: "2026-08-12T11:00:00Z", power_w: 1_000, measured_power_w: null, estimated_power_w: 1_000 },
      { timestamp: "2026-08-12T12:00:00Z", power_w: null, measured_power_w: null, estimated_power_w: null },
    ], 25, 48);

    expect(points[0].cumulative_recorded_cost_gbp).toBeCloseTo(0.22);
    expect(points[0].estimated_cost_gbp).toBeNull();
    expect(points[1].cumulative_recorded_cost_gbp).toBeCloseTo(0.22);
    expect(points[1].cumulative_estimated_cost_gbp).toBeCloseTo(0.27);
    expect(points[1].cumulative_cost_gbp).toBeCloseTo(0.49);
    expect(points[2].recorded_cost_gbp).toBeNull();
    expect(points[2].estimated_cost_gbp).toBeNull();
    expect(points[2].power_w).toBeNull();
    expect(points[2].recording_missing).toBe(true);
    expect(points[2].cumulative_cost_gbp).toBeNull();
    expect(points[2].cost_coverage_complete).toBe(false);
  });

  it("prices the same partial recorded power shown by the forecast chart", () => {
    const point = {
      timestamp: "2026-08-12T10:00:00Z",
      power_w: null,
      measured_power_w: null,
      known_power_w: 400,
      estimated_power_w: null,
    };
    const [cost] = cumulativeEnergyCostPoints([point], 25);

    expect(recordedEnergyPower(point)).toBe(400);
    expect(cost.recorded_power_w).toBe(400);
    expect(cost.recorded_cost_gbp).toBeCloseTo(0.1);
    expect(cost.recording_missing).toBe(false);
  });

  it("joins a forecast only to the immediately preceding recorded value", () => {
    const joined = forecastValuesWithRecordedHandoff(
      [{ recorded: 100, estimated: null }, { recorded: null, estimated: 120 }],
      (point) => point.recorded,
      (point) => point.estimated,
    );
    const genuineGap = forecastValuesWithRecordedHandoff(
      [
        { recorded: 100, estimated: null },
        { recorded: null, estimated: null },
        { recorded: null, estimated: 120 },
      ],
      (point) => point.recorded,
      (point) => point.estimated,
    );

    expect(joined).toEqual([
      { handoff: true, value: 100 },
      { handoff: false, value: 120 },
    ]);
    expect(genuineGap).toEqual([
      { handoff: false, value: null },
      { handoff: false, value: null },
      { handoff: false, value: 120 },
    ]);
  });

  it("prices each forecast point with the provider interval active at that time", () => {
    const points = cumulativeEnergyCostPoints([
      { timestamp: "2026-08-12T10:00:00Z", power_w: 1_000, estimated_power_w: 1_000 },
      { timestamp: "2026-08-12T11:00:00Z", power_w: 1_000, estimated_power_w: 1_000 },
    ], 99, 0, [
      { starts_at: "2026-08-12T10:00:00Z", ends_at: "2026-08-12T11:00:00Z", unit_rate_minor_per_kwh: 10 },
      { starts_at: "2026-08-12T11:00:00Z", ends_at: "2026-08-12T12:00:00Z", unit_rate_minor_per_kwh: 30 },
    ]);

    expect(points[0].estimated_cost_gbp).toBeCloseTo(0.1);
    expect(points[1].estimated_cost_gbp).toBeCloseTo(0.3);
    expect(points[1].cumulative_cost_gbp).toBeCloseTo(0.4);
  });

  it("does not count the standing charge twice when a point has measured and modelled components", () => {
    const [point] = cumulativeEnergyCostPoints([
      { timestamp: "2026-08-12T10:00:00Z", power_w: 1_000, measured_power_w: 800, estimated_power_w: 200 },
    ], 25, 48);

    expect(point.recorded_cost_gbp).toBeCloseTo(0.22);
    expect(point.estimated_cost_gbp).toBeCloseTo(0.05);
    expect(point.cumulative_cost_gbp).toBeCloseTo(0.27);
  });
});
