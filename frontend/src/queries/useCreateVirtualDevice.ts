import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useCreateVirtualDevice() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: api.createVirtualDevice,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
      void queryClient.invalidateQueries({ queryKey: queryKeys.cameras });
      void queryClient.invalidateQueries({ queryKey: queryKeys.energyOverview });
    },
  });
}
