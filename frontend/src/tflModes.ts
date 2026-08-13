import type { TflOverview } from "./types";

export type TflModeId = "tube" | "overground" | "dlr" | "elizabeth" | "tram";

export type TflMode = {
  id: TflModeId;
  label: string;
  description: string;
  lineIds: readonly string[];
};

export const TFL_MODES: readonly TflMode[] = [
  {
    id: "tube",
    label: "Tube",
    description: "All 11 London Underground lines",
    lineIds: ["bakerloo", "central", "circle", "district", "hammersmith-city", "jubilee", "metropolitan", "northern", "piccadilly", "victoria", "waterloo-city"],
  },
  {
    id: "overground",
    label: "Overground",
    description: "Liberty, Lioness, Mildmay, Suffragette, Weaver and Windrush lines",
    lineIds: ["liberty", "lioness", "mildmay", "suffragette", "weaver", "windrush"],
  },
  { id: "dlr", label: "DLR", description: "Docklands Light Railway", lineIds: ["dlr"] },
  { id: "elizabeth", label: "Elizabeth line", description: "Elizabeth line services", lineIds: ["elizabeth"] },
  { id: "tram", label: "Tram", description: "London Trams", lineIds: ["tram"] },
];

const modeByLine = new Map(TFL_MODES.flatMap((mode) => mode.lineIds.map((lineId) => [lineId, mode.id] as const)));

export function tflModeForLine(lineId: string): TflModeId | undefined {
  return modeByLine.get(lineId);
}

export function tflOverviewForModes(overview: TflOverview, modes: ReadonlySet<TflModeId>): TflOverview {
  return {
    ...overview,
    lines: overview.lines.filter((line) => {
      const mode = tflModeForLine(line.id);
      return mode !== undefined && modes.has(mode);
    }),
    vehicles: overview.vehicles.filter((vehicle) => {
      const mode = tflModeForLine(vehicle.line_id);
      return mode !== undefined && modes.has(mode);
    }),
  };
}

export function setTflModeLines(lineIds: readonly string[], mode: TflMode, enabled: boolean): string[] {
  const next = new Set(lineIds);
  for (const lineId of mode.lineIds) {
    if (enabled) next.add(lineId);
    else next.delete(lineId);
  }
  return [...next];
}

export function hasTflModeLines(lineIds: readonly string[], mode: TflMode): boolean {
  const selected = new Set(lineIds);
  return mode.lineIds.every((lineId) => selected.has(lineId));
}
