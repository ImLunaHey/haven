import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useEnergyTariffQuery() {
  return useQuery({
    queryKey: queryKeys.energyTariffSnapshot,
    queryFn: api.energyTariff,
    refetchInterval: 15 * 60 * 1_000,
  });
}
