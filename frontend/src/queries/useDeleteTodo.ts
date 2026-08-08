import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
export function useDeleteTodo() {
  const client = useQueryClient();
  return useMutation({ mutationFn: api.deleteTodo, onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.todos }) });
}
