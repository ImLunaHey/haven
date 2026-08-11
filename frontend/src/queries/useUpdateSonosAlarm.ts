import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { SonosAlarmInput } from "../types";
import { invalidateSonos } from "./invalidateSonos";

export function useUpdateSonosAlarm() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: SonosAlarmInput }) =>
      api.updateSonosAlarm(id, input),
    onSuccess: () => invalidateSonos(client),
  });
}
