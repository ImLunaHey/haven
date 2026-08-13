import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpdateEnergyTariffInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateEnergyTariffSettings() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: UpdateEnergyTariffInput) => api.updateEnergyTariffSettings(input),
    onSuccess: (settings) => {
      client.setQueryData(queryKeys.energyTariff, settings);
      void client.invalidateQueries({ queryKey: queryKeys.energyTariffSnapshot });
    },
  });
}
