export function readNumberInput(input: HTMLInputElement, fallback: number) {
  if (input.value === "") return 0;
  return Number.isFinite(input.valueAsNumber) ? input.valueAsNumber : fallback;
}

export function readFiniteNumber(value: string, fallback: number) {
  const parsed = Number(value);
  return Number.isFinite(parsed) ? parsed : fallback;
}
