import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { AutomationInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useCreateAutomation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: AutomationInput) => api.createAutomation(input),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
