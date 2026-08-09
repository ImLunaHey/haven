import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useProtectDiagnosticsQuery() {
  return useQuery({ queryKey: queryKeys.protectDiagnostics, queryFn: api.protectDiagnostics });
}
