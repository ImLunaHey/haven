import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { SamsungTvAuthorizationInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useForgetSamsungTvAuthorization() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: SamsungTvAuthorizationInput) => api.forgetSamsungTvAuthorization(input),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.samsungTvDevices });
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
    },
  });
}
