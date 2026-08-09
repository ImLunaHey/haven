import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useMediaQuery() {
  return useQuery({
    queryKey: queryKeys.media,
    queryFn: api.media,
    staleTime: 10_000,
  });
}
