import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { DeviceControlPolicy } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateDeviceControlPolicy() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, controlPolicy }: { id: string; controlPolicy: DeviceControlPolicy }) =>
      api.updateDeviceControlPolicy(id, controlPolicy),
    onSuccess: (device) => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
      void queryClient.invalidateQueries({ queryKey: queryKeys.deviceDetail(device.id) });
      void queryClient.invalidateQueries({ queryKey: queryKeys.automationPacks });
    },
  });
}
