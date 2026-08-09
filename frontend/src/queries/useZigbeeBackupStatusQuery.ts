import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useZigbeeBackupStatusQuery() {
  return useQuery({
    queryKey: queryKeys.zigbeeBackup,
    queryFn: api.zigbeeBackupStatus,
    staleTime: 30_000,
  });
}
