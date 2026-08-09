import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useCancelZigbeeOta(deviceId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => api.cancelZigbeeOta(deviceId),
    onSuccess: (status) => queryClient.setQueryData(queryKeys.zigbeeOta(deviceId), status),
  });
}
