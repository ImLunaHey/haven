import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
import type { DlnaSortOrder } from "../types";

export function useDlnaBrowseQuery(serverId?: string, objectId = "0", search = "", sort: DlnaSortOrder = "default") {
  return useQuery({
    queryKey: queryKeys.dlnaBrowse(serverId, objectId, search, sort),
    queryFn: () => api.dlnaBrowse(serverId!, objectId, 0, 100, search, sort),
    enabled: Boolean(serverId),
    staleTime: 30_000,
  });
}
