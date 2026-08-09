import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { MediaCommand } from "../types";
import { queryKeys } from "./queryKeys";

export function useMediaCommand() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ sessionId, command }: { sessionId: string; command: MediaCommand }) =>
      api.mediaCommand(sessionId, command),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: queryKeys.media }),
  });
}
