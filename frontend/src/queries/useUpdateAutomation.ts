import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { AutomationInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateAutomation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: string; input: AutomationInput }) =>
      api.updateAutomation(id, input),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
