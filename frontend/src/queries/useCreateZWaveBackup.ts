import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useCreateZWaveBackup() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: api.createZWaveBackup,
    onSuccess: (status) => client.setQueryData(queryKeys.zWaveBackup, status),
  });
}
