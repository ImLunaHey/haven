import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { CalendarEventInput } from "../types";
import { queryKeys } from "./queryKeys";
export function useUpdateCalendarEvent() {
  const client = useQueryClient();
  return useMutation({ mutationFn: ({ id, input }: { id: string; input: CalendarEventInput }) => api.updateCalendarEvent(id, input), onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.calendar }) });
}
