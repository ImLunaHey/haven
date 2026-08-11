import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useSonosQueueQuery(groupId?: string, enabled = true) {
  return useQuery({
    queryKey: queryKeys.sonosQueue(groupId),
    queryFn: () => api.sonosQueue(groupId!),
    enabled: enabled && Boolean(groupId),
    staleTime: 5_000,
  });
}
