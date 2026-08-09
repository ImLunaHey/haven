import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useInstallDeviceAutomationSuggestion() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ deviceId, key }: { deviceId: string; key: string }) =>
      api.installDeviceAutomationSuggestion(deviceId, key),
    onSuccess: (_, variables) => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.deviceAutomationSuggestions(variables.deviceId),
      });
    },
  });
}
