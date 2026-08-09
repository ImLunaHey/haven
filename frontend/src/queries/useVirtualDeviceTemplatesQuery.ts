import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useVirtualDeviceTemplatesQuery() {
  return useQuery({
    queryKey: queryKeys.virtualDeviceTemplates,
    queryFn: api.virtualDeviceTemplates,
    staleTime: Number.POSITIVE_INFINITY,
  });
}
