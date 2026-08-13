import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useEnergyTariffProvidersQuery() {
  return useQuery({
    queryKey: queryKeys.energyTariffProviders,
    queryFn: api.energyTariffProviders,
  });
}
