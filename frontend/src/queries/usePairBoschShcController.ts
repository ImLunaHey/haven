import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { BoschShcPairingInput } from "../types";
import { queryKeys } from "./queryKeys";

export function usePairBoschShcController() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: BoschShcPairingInput) => api.pairBoschShcController(input),
    onSuccess: (settings) => {
      client.setQueryData(queryKeys.integrationSettings, settings);
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void client.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
    },
  });
}
