import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useReolinkCameraDetailsQuery(cameraId?: string) {
  return useQuery({
    queryKey: queryKeys.reolinkCameraDetails(cameraId),
    queryFn: () => api.reolinkCameraDetails(cameraId ?? ""),
    enabled: Boolean(cameraId),
    staleTime: 10_000,
  });
}
