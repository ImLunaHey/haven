import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { TtsSynthesisInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useSynthesizeSpeech() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({
      input,
      renderer,
    }: {
      input: TtsSynthesisInput;
      renderer?: { deviceId: string; sourceCapabilityId: string; playbackCapabilityId: string };
    }) => {
      const synthesis = await api.synthesizeSpeech(input);
      if (renderer) {
        const source = new URL(synthesis.audio_url, window.location.origin).toString();
        await api.command(renderer.deviceId, renderer.sourceCapabilityId, source);
        await api.command(renderer.deviceId, renderer.playbackCapabilityId, "play");
      }
      return synthesis;
    },
    onSuccess: (_data, { renderer }) => {
      if (!renderer) return;
      void client.invalidateQueries({ queryKey: queryKeys.homeShell });
      void client.invalidateQueries({ queryKey: queryKeys.media });
    },
  });
}
