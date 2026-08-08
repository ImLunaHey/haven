import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { SceneInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useCreateScene() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: SceneInput) => api.createScene(input),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
