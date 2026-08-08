import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
export function useConversation() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: api.conversation,
    onSuccess: (result) => {
      if (result.action === "todo_created") void client.invalidateQueries({ queryKey: queryKeys.todos });
      if (result.action === "device_command" || result.action === "scene_activated") void client.invalidateQueries({ queryKey: queryKeys.homeShell });
    },
  });
}
