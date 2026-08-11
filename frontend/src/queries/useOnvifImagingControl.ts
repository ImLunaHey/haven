import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { OnvifImagingInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useOnvifImagingControl(cameraId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: OnvifImagingInput) => api.updateOnvifImaging(cameraId, input),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.onvifCameraDetails(cameraId) });
      void client.invalidateQueries({ queryKey: queryKeys.cameras });
      void client.invalidateQueries({ queryKey: queryKeys.homeShell });
      void client.invalidateQueries({ queryKey: queryKeys.activity });
    },
  });
}
