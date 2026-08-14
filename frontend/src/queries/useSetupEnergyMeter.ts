import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpdateEnergyMeterSetupInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useSetupEnergyMeter() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ deviceId, input }: { deviceId: string; input: UpdateEnergyMeterSetupInput }) =>
      api.setupEnergyMeter(deviceId, input),
    onSuccess: (topology) => {
      client.setQueryData(queryKeys.energyMeterTopology, topology);
      void client.invalidateQueries({ queryKey: queryKeys.energyOverview });
      void client.invalidateQueries({ queryKey: queryKeys.energyMeterDetailRoot });
    },
  });
}
