import { useMutation, useQueryClient } from "@tanstack/react-query";
import { authClient } from "../authClient";
import { queryKeys } from "./queryKeys";

export function useGuestLogin() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async () => {
      const result = await authClient.signIn.anonymous();
      if (result.error) {
        throw new Error(result.error.message ?? "Guest access is unavailable");
      }
      return result.data;
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
    },
  });
}
