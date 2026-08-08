import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
export function useTodosQuery() {
  return useQuery({ queryKey: queryKeys.todos, queryFn: api.todos });
}
