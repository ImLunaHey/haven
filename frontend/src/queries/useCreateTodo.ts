import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { TodoInput } from "../types";
import { queryKeys } from "./queryKeys";
export function useCreateTodo() {
  const client = useQueryClient();
  return useMutation({ mutationFn: (input: TodoInput) => api.createTodo(input), onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.todos }) });
}
