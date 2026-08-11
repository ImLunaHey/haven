import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { invalidateSonos } from "./invalidateSonos";

export function useDeleteSonosAlarm() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: api.deleteSonosAlarm,
    onSuccess: () => invalidateSonos(client),
  });
}
