type TimeSeriesValue = {
  value: number | null;
  lower?: number | null;
  upper?: number | null;
};

export function timeSeriesExtent(
  series: ReadonlyArray<{ data: readonly TimeSeriesValue[] }>,
): [number, number] | undefined {
  const values = series.flatMap(({ data }) =>
    data.flatMap(({ value, lower, upper }) =>
      [value, lower, upper].filter(
        (candidate): candidate is number =>
          typeof candidate === "number" && Number.isFinite(candidate),
      ),
    ),
  );

  if (values.length === 0) return undefined;
  return [Math.min(...values), Math.max(...values)];
}
