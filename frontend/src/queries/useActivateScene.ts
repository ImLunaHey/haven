import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useActivateScene() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (sceneId: string) => api.activateScene(sceneId),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
