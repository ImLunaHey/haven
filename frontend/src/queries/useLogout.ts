import { useMutation, useQueryClient } from "@tanstack/react-query";
import { authClient } from "../authClient";
import { queryKeys } from "./queryKeys";

export function useLogout() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async () => {
      const result = await authClient.signOut();
      if (result.error) {
        throw new Error(result.error.message ?? "Sign out failed");
      }
    },
    onSuccess: async () => {
      queryClient.removeQueries({ queryKey: queryKeys.homeShell });
    },
  });
}
