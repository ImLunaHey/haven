import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useOnvifCameraDiscoveryQuery() {
  return useQuery({
    queryKey: queryKeys.onvifCameraDiscovery,
    queryFn: api.discoverOnvifCameras,
    enabled: false,
    staleTime: 30_000,
  });
}
