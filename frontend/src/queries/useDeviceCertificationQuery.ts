import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useDeviceCertificationQuery(deviceId: string) {
  return useQuery({
    queryKey: queryKeys.deviceCertification(deviceId),
    queryFn: () => api.deviceCertification(deviceId),
    retry: false,
  });
}
