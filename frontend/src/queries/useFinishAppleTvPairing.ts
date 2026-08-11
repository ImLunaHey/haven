import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { AppleTvPairFinishInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useFinishAppleTvPairing() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: AppleTvPairFinishInput) => api.finishAppleTvPairing(input),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.appleTvController });
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void client.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
    },
  });
}
