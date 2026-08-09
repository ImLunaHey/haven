import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { HomeKitPairInput } from "../types";
import { queryKeys } from "./queryKeys";

export function usePairHomeKit() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: HomeKitPairInput) => api.pairHomeKit(input),
    onSuccess: (status) => {
      client.setQueryData(queryKeys.homeKitController, status);
      void client.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
    },
  });
}
