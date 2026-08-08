import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { TodoInput } from "../types";
import { queryKeys } from "./queryKeys";
export function useUpdateTodo() {
  const client = useQueryClient();
  return useMutation({ mutationFn: ({ id, input }: { id: string; input: TodoInput }) => api.updateTodo(id, input), onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.todos }) });
}
