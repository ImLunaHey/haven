import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { ZWaveOperationInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useZWaveOperation() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: ZWaveOperationInput) => api.operateZWave(input),
    onSuccess: (status) => {
      client.setQueryData(queryKeys.zWaveController, status);
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void client.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
    },
  });
}
