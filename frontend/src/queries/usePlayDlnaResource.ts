import { useMutation } from "@tanstack/react-query";
import { api } from "../api";

export function usePlayDlnaResource() {
  return useMutation({
    mutationFn: async ({ deviceId, sourceCapabilityId, playbackCapabilityId, url }: { deviceId: string; sourceCapabilityId: string; playbackCapabilityId: string; url: string }) => {
      await api.command(deviceId, sourceCapabilityId, url);
      await api.command(deviceId, playbackCapabilityId, "play");
    },
  });
}
