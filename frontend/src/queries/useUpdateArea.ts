import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useUpdateArea() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, name }: { id: string; name: string }) => api.updateArea(id, { name }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}
