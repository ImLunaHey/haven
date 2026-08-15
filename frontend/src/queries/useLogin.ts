import { useMutation, useQueryClient } from "@tanstack/react-query";
import { authClient } from "../authClient";
import { queryKeys } from "./queryKeys";

export function useLogin() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({
      username,
      password,
    }: {
      username: string;
      password: string;
    }) => {
      const result = await authClient.signIn.username({ username, password });
      if (result.error) {
        throw new Error(result.error.message ?? "Sign in failed");
      }
      if ((result.data as { twoFactorRedirect?: boolean } | null)?.twoFactorRedirect) {
        const passkey = await authClient.signIn.passkey();
        if (passkey.error) {
          await authClient.signOut();
          throw new Error(passkey.error.message ?? "Passkey verification failed");
        }
      }
      return result.data;
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
    },
  });
}
