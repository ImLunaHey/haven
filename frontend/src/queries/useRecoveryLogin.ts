import { useMutation, useQueryClient } from "@tanstack/react-query";
import { authClient } from "../authClient";
import { queryKeys } from "./queryKeys";

export function useRecoveryLogin() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (code: string) => {
      const result = await authClient.twoFactor.verifyBackupCode({ code });
      if (result.error) {
        throw new Error(result.error.message ?? "That recovery code was not accepted.");
      }
      return result.data;
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
    },
  });
}

export function usePasskeyRetry() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async () => {
      const result = await authClient.signIn.passkey();
      if (result.error) {
        throw new Error(result.error.message ?? "Passkey verification failed.");
      }
      return result.data;
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
    },
  });
}
