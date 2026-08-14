import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export type EnergyMeterRange = "24h" | "7d" | "30d";

export function useEnergyMeterDetailQuery(deviceId: string | null, range: EnergyMeterRange) {
  return useQuery({
    queryKey: queryKeys.energyMeterDetail(deviceId ?? undefined, range),
    queryFn: () => api.energyMeterDetail(deviceId!, range),
    enabled: deviceId != null,
    placeholderData: keepPreviousData,
    staleTime: 30_000,
    refetchInterval: 60_000,
  });
}
