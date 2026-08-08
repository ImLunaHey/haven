import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { ClaimDeviceInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useClaimDiscoveredDevice() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: ClaimDeviceInput) => api.claimDiscoveredDevice(input),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
      void queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
    },
  });
}
