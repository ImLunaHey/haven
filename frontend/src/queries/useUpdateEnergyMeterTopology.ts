import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpdateEnergyMeterLinksInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateEnergyMeterTopology() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: UpdateEnergyMeterLinksInput) => api.updateEnergyMeterTopology(input),
    onSuccess: (topology) => {
      client.setQueryData(queryKeys.energyMeterTopology, topology);
      void client.invalidateQueries({ queryKey: queryKeys.energyOverview });
      void client.invalidateQueries({ queryKey: queryKeys.energyForecast });
    },
  });
}
