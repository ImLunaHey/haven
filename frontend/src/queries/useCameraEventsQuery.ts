import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useCameraEventsQuery(cameraId?: string, limit = 100) {
  return useQuery({
    queryKey: queryKeys.cameraEvents(cameraId, limit),
    queryFn: () => api.cameraEvents(cameraId, limit),
    staleTime: 15_000,
  });
}
