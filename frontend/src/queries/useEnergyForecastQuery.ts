import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useEnergyForecastQuery() {
  return useQuery({
    queryKey: queryKeys.energyForecast,
    queryFn: api.energyForecast,
    staleTime: 60_000,
    refetchInterval: 5 * 60_000,
  });
}
