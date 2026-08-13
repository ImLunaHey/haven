import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useEnergyTariffSettingsQuery() {
  return useQuery({
    queryKey: queryKeys.energyTariff,
    queryFn: api.energyTariffSettings,
  });
}
