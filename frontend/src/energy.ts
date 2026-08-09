export function formatPower(watts: number) {
  const absolute = Math.abs(watts);
  return absolute >= 1_000
    ? `${(watts / 1_000).toFixed(2)} kW`
    : `${Math.round(watts)} W`;
}

export function formatEnergy(kwh: number) {
  return `${kwh.toFixed(2)} kWh`;
}
