import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { HueRegistrationInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useRegisterHueBridge() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: HueRegistrationInput) => api.registerHueBridge(input),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void client.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
      void client.invalidateQueries({ queryKey: queryKeys.homeShell });
    },
  });
}
