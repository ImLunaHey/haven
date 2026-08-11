import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { invalidateSonos } from "./invalidateSonos";

export function useSetSonosAlarmEnabled() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ id, enabled }: { id: number; enabled: boolean }) =>
      api.setSonosAlarmEnabled(id, enabled),
    onSuccess: () => invalidateSonos(client),
  });
}
