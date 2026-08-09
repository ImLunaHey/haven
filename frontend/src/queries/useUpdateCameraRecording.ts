import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { CameraRecordingInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateCameraRecording(cameraId: string) {
  const client = useQueryClient();
  return useMutation<void, Error, CameraRecordingInput>({
    mutationFn: (input) => api.updateCameraRecording(cameraId, input),
    onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.cameras }),
    onSettled: () => client.invalidateQueries({ queryKey: queryKeys.protectDiagnostics }),
  });
}
