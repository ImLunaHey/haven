import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { AppleTvForgetInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useForgetAppleTv() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: AppleTvForgetInput) => api.forgetAppleTv(input),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.appleTvController });
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void client.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
    },
  });
}
