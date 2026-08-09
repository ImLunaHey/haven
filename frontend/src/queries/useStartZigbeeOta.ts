import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useStartZigbeeOta(deviceId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (file: File) => api.startZigbeeOta(deviceId, file),
    onSuccess: (status) => queryClient.setQueryData(queryKeys.zigbeeOta(deviceId), status),
  });
}
