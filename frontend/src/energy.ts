export function formatPower(watts: number) {
  const absolute = Math.abs(watts);
  return absolute >= 1_000
    ? `${(watts / 1_000).toFixed(2)} kW`
    : `${Math.round(watts)} W`;
}

export function formatEnergy(kwh: number) {
  return `${kwh.toFixed(2)} kWh`;
}

export const ELECTRICITY_PRICE_CAP = {
  unitRatePencePerKwh: 26.11,
  standingChargePencePerDay: 57.19,
  period: "Jul–Sep 2026",
} as const;

export function effectiveElectricityTariff(unitRatePencePerKwh?: number | null) {
  if (unitRatePencePerKwh != null) {
    return {
      unitRatePencePerKwh,
      standingChargePencePerDay: 0,
      isPriceCapFallback: false,
    };
  }
  return {
    ...ELECTRICITY_PRICE_CAP,
    isPriceCapFallback: true,
  };
}

export function formatEnergyCost(
  kwh: number,
  unitRatePencePerKwh: number,
  standingChargePence = 0,
  currency = "GBP",
) {
  return new Intl.NumberFormat("en-GB", {
    style: "currency",
    currency,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format((kwh * unitRatePencePerKwh + standingChargePence) / 100);
}

export function formatMajorCurrency(value: number, currency = "GBP") {
  return new Intl.NumberFormat("en-GB", {
    style: "currency",
    currency,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(value);
}

export function recordedEnergyPower(point: {
  measured_power_w?: number | null;
  known_power_w?: number | null;
}) {
  return point.measured_power_w ?? point.known_power_w ?? null;
}

export function forecastValuesWithRecordedHandoff<T>(
  points: T[],
  recordedValue: (point: T) => number | null,
  estimatedValue: (point: T) => number | null,
) {
  const firstEstimatedIndex = points.findIndex((point) => estimatedValue(point) != null);
  const handoffIndex = firstEstimatedIndex > 0
    && recordedValue(points[firstEstimatedIndex - 1]) != null
    ? firstEstimatedIndex - 1
    : -1;

  return points.map((point, index) => ({
    handoff: index === handoffIndex,
    value: estimatedValue(point) ?? (index === handoffIndex ? recordedValue(point) : null),
  }));
}

export function cumulativeEnergyCostPoints<T extends {
    timestamp: string;
    power_w: number | null;
    measured_power_w?: number | null;
    known_power_w?: number | null;
    estimated_power_w?: number | null;
    duration_hours?: number;
  }>(
  points: T[],
  unitRatePencePerKwh: number,
  standingChargePencePerDay = 0,
  rates: Array<{
    starts_at: string;
    ends_at: string;
    unit_rate_minor_per_kwh: number;
  }> = [],
) {
  let cumulativeRecordedCostGbp = 0;
  let cumulativeEstimatedCostGbp = 0;
  let costCoverageComplete = true;
  return points.map((point) => {
    const durationHours = point.duration_hours ?? 1;
    const hasComponentData = point.measured_power_w !== undefined
      || point.known_power_w !== undefined
      || point.estimated_power_w !== undefined;
    const measuredPowerW = point.measured_power_w ?? null;
    const recordedPowerW = recordedEnergyPower(point);
    const estimatedPowerW = point.estimated_power_w
      ?? (hasComponentData ? null : point.power_w);
    const standingChargeGbp = standingChargePencePerDay / 24 * durationHours / 100;
    const timestamp = new Date(point.timestamp).getTime();
    const timedRate = rates.find((rate) => {
      return new Date(rate.starts_at).getTime() <= timestamp
        && timestamp < new Date(rate.ends_at).getTime();
    })?.unit_rate_minor_per_kwh ?? unitRatePencePerKwh;
    const recordedCostGbp = recordedPowerW == null ? null : recordedPowerW / 1_000
      * durationHours * timedRate / 100 + standingChargeGbp;
    const estimatedCostGbp = estimatedPowerW == null ? null : estimatedPowerW / 1_000
      * durationHours * timedRate / 100 + (recordedPowerW == null ? standingChargeGbp : 0);
    const recordingMissing = recordedPowerW == null && estimatedPowerW == null;
    if (recordingMissing) costCoverageComplete = false;
    if (recordedCostGbp != null) cumulativeRecordedCostGbp += recordedCostGbp;
    if (estimatedCostGbp != null) cumulativeEstimatedCostGbp += estimatedCostGbp;
    return {
      ...point,
      measured_power_w: measuredPowerW,
      recorded_power_w: recordedPowerW,
      estimated_power_w: estimatedPowerW,
      duration_hours: durationHours,
      unit_rate_minor_per_kwh: timedRate,
      recorded_cost_gbp: recordedCostGbp,
      estimated_cost_gbp: estimatedCostGbp,
      cumulative_recorded_cost_gbp: cumulativeRecordedCostGbp,
      cumulative_estimated_cost_gbp: cumulativeEstimatedCostGbp,
      cumulative_cost_gbp: costCoverageComplete
        ? cumulativeRecordedCostGbp + cumulativeEstimatedCostGbp
        : null,
      cost_coverage_complete: costCoverageComplete,
      recording_missing: recordingMissing,
    };
  });
}
