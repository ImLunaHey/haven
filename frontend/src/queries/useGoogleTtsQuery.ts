import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useGoogleTtsQuery() {
  return useQuery({ queryKey: queryKeys.googleTts, queryFn: api.googleTts });
}
