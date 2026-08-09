import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function authStatusRefetchInterval(query: { state: { status: string } }) {
  return query.state.status === "error" ? 2_000 : false;
}

export function useAuthStatusQuery() {
  return useQuery({
    queryKey: queryKeys.authStatus,
    queryFn: api.authStatus,
    staleTime: 30_000,
    retry: 2,
    refetchInterval: authStatusRefetchInterval,
    refetchIntervalInBackground: true,
  });
}
