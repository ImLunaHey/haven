import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useEnergyQuery() {
  return useQuery({
    queryKey: queryKeys.energyOverview,
    queryFn: api.energy,
    staleTime: 4_000,
    refetchInterval: 15_000,
  });
}
