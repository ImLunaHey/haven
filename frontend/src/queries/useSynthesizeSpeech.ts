import { useMutation } from "@tanstack/react-query";
import { api } from "../api";
import type { TtsSynthesisInput } from "../types";

export function useSynthesizeSpeech() {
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
  });
}
