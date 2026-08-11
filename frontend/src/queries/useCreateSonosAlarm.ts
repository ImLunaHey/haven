import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { SonosAlarmInput } from "../types";
import { invalidateSonos } from "./invalidateSonos";

export function useCreateSonosAlarm() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: SonosAlarmInput) => api.createSonosAlarm(input),
    onSuccess: () => invalidateSonos(client),
  });
}
