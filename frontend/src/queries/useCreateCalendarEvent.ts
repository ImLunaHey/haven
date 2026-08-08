import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { CalendarEventInput } from "../types";
import { queryKeys } from "./queryKeys";
export function useCreateCalendarEvent() {
  const client = useQueryClient();
  return useMutation({ mutationFn: (input: CalendarEventInput) => api.createCalendarEvent(input), onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.calendar }) });
}
