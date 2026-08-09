import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useRestoreZigbeeNetwork() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (file: File) => api.restoreZigbeeNetwork(file),
    onSuccess: (status) => {
      queryClient.setQueryData(queryKeys.zigbeeCommissioning, status);
      void queryClient.invalidateQueries({ queryKey: queryKeys.zigbeeBackup });
      void queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void queryClient.invalidateQueries({ queryKey: queryKeys.health });
    },
  });
}
