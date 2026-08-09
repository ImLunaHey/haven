import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useMediaLibraryQuery() {
  return useQuery({
    queryKey: queryKeys.mediaLibrary,
    queryFn: api.mediaLibrary,
    staleTime: 5 * 60 * 1000,
  });
}
