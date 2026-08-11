import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { OnvifPtzInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useOnvifPtz(cameraId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: OnvifPtzInput) => api.onvifPtz(cameraId, input),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.onvifCameraDetails(cameraId) });
      void client.invalidateQueries({ queryKey: queryKeys.cameras });
      void client.invalidateQueries({ queryKey: queryKeys.activity });
    },
  });
}
