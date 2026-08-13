import type { RailOverview } from "./types";

export function railProviderActivity(network: RailOverview): { status: string; detail: string } {
  const trainCount = network.vehicles.length;
  if (network.status === "connected") {
    return trainCount > 0
      ? { status: "Feed connected", detail: `${trainCount} active train ${trainCount === 1 ? "estimate" : "estimates"}` }
      : { status: "Feed connected", detail: "No active trains at this time" };
  }
  if (trainCount > 0) return { status: `Feed ${network.status}`, detail: `${trainCount} cached train ${trainCount === 1 ? "estimate" : "estimates"}` };
  return { status: `Feed ${network.status}`, detail: "No current train data" };
}
