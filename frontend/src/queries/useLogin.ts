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
      const signIn = result.data as {
        twoFactorRedirect?: boolean;
        mfaSetupRequired?: boolean;
      } | null;
      if (signIn?.twoFactorRedirect && signIn.mfaSetupRequired) {
        const enrollment = await authClient.passkey.addPasskey({ name: "Haven passkey" });
        if (enrollment.error) {
          throw new Error(enrollment.error.message ?? "Passkey enrollment failed");
        }
      } else if (signIn?.twoFactorRedirect) {
        const passkey = await authClient.signIn.passkey();
        if (passkey.error) {
          return {
            recoveryRequired: true as const,
            passkeyError: passkey.error.message ?? "Passkey verification failed",
          };
        }
      }
      return { recoveryRequired: false as const };
    },
    onSuccess: async (result) => {
      if (!result.recoveryRequired) {
        await queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
      }
    },
  });
}
