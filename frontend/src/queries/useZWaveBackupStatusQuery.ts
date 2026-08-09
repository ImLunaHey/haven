import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useZWaveBackupStatusQuery(enabled = true) {
  return useQuery({
    queryKey: queryKeys.zWaveBackup,
    queryFn: api.zWaveBackupStatus,
    enabled,
  });
}
