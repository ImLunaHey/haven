import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useLogout() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: api.logout,
    onSuccess: async () => {
      queryClient.removeQueries({ queryKey: queryKeys.homeShell });
      await queryClient.invalidateQueries({ queryKey: queryKeys.authStatus });
    },
  });
}
