import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { MatterCommissionInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useCommissionMatterDevice() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: MatterCommissionInput) => api.commissionMatterDevice(input),
    onSuccess: (status) => {
      client.setQueryData(queryKeys.matterCommissioning, status);
      client.setQueryData(queryKeys.matterDiscovery, []);
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void client.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
    },
  });
}
