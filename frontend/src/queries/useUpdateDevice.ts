import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpdateDeviceInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateDevice() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: string; input: UpdateDeviceInput }) =>
      api.updateDevice(id, input),
    onSuccess: (device) => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
      void queryClient.invalidateQueries({ queryKey: queryKeys.deviceDetail(device.id) });
    },
  });
}
