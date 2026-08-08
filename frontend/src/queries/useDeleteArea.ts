import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useDeleteArea() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.deleteArea(id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
