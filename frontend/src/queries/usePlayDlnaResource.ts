import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { DlnaPlaybackInput } from "../types";
import { queryKeys } from "./queryKeys";

export function usePlayDlnaResource() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: DlnaPlaybackInput) => api.playDlnaResource(input),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.media });
      void client.invalidateQueries({ queryKey: queryKeys.mediaLibrary });
    },
  });
}
