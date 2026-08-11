import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useOnvifCameraDetailsQuery(cameraId?: string) {
  return useQuery({
    queryKey: queryKeys.onvifCameraDetails(cameraId),
    queryFn: () => api.onvifCameraDetails(cameraId ?? ""),
    enabled: Boolean(cameraId),
    staleTime: 10_000,
  });
}
