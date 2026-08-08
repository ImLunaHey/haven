import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { SceneInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateScene() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: string; input: SceneInput }) =>
      api.updateScene(id, input),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
