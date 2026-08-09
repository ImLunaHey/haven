import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useRestoreZWaveBackup() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (file: File) => api.restoreZWaveBackup(file),
    onSuccess: (status) => {
      client.setQueryData(queryKeys.zWaveController, status);
      void client.invalidateQueries({ queryKey: queryKeys.zWaveBackup });
    },
  });
}
