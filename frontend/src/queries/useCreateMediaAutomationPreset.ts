import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { Automation, MediaAutomationPresetInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useCreateMediaAutomationPreset() {
  const client = useQueryClient();
  return useMutation<Automation[], Error, MediaAutomationPresetInput>({
    mutationFn: (input) => api.createMediaAutomationPreset(input),
    onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
