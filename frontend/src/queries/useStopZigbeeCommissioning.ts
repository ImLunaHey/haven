import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useStopZigbeeCommissioning() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => api.stopZigbeeCommissioning(),
    onSuccess: (status) => {
      queryClient.setQueryData(queryKeys.zigbeeCommissioning, status);
      void queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers });
    },
  });
}
