import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { AreaInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useCreateArea() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: AreaInput) => api.createArea(input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
