import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
export function useDeleteCalendarEvent() {
  const client = useQueryClient();
  return useMutation({ mutationFn: api.deleteCalendarEvent, onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.calendar }) });
}
