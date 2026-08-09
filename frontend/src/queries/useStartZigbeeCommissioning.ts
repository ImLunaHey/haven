import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
import type { StartZigbeeCommissioningInput, ZigbeeCommissioningStatus } from "../types";

export function useStartZigbeeCommissioning() {
  const queryClient = useQueryClient();
  return useMutation<ZigbeeCommissioningStatus, Error, StartZigbeeCommissioningInput>({
    mutationFn: (input) => api.startZigbeeCommissioning(input),
    onSuccess: (status) => {
      queryClient.setQueryData(queryKeys.zigbeeCommissioning, status);
      void queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers });
    },
  });
}
