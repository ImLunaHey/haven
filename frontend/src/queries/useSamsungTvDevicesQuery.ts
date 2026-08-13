import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useSamsungTvDevicesQuery(enabled = true) {
  return useQuery({
    queryKey: queryKeys.samsungTvDevices,
    queryFn: api.samsungTvDevices,
    enabled,
  });
}
