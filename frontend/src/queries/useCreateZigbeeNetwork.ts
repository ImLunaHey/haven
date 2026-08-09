import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
import type { CreateZigbeeNetworkInput, ZigbeeCommissioningStatus } from "../types";

export function useCreateZigbeeNetwork() {
  const queryClient = useQueryClient();
  return useMutation<ZigbeeCommissioningStatus, Error, CreateZigbeeNetworkInput>({
    mutationFn: (input) => api.createZigbeeNetwork(input),
    onSuccess: (status) => {
      queryClient.setQueryData(queryKeys.zigbeeCommissioning, status);
      void queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void queryClient.invalidateQueries({ queryKey: queryKeys.health });
    },
  });
}
