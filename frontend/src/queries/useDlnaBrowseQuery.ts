import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useDlnaBrowseQuery(serverId?: string, objectId = "0") {
  return useQuery({
    queryKey: queryKeys.dlnaBrowse(serverId, objectId),
    queryFn: () => api.dlnaBrowse(serverId!, objectId),
    enabled: Boolean(serverId),
    staleTime: 30_000,
  });
}
