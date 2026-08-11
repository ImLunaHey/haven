import { useMutation } from "@tanstack/react-query";
import { api } from "../api";
import type { DlnaPlaybackInput } from "../types";

export function usePlayDlnaResource() {
  return useMutation({
    mutationFn: (input: DlnaPlaybackInput) => api.playDlnaResource(input),
  });
}
