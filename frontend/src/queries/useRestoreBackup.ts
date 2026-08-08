import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";

export function useRestoreBackup() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (file: File) => api.restoreBackup(file),
    onSuccess: async () => {
      await queryClient.invalidateQueries();
    },
  });
}
