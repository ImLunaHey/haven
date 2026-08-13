import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpsertNotificationDestinationInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useNotificationDestinationsQuery() {
  return useQuery({
    queryKey: queryKeys.notificationDestinations,
    queryFn: api.notificationDestinations,
  });
}

export function useUpsertNotificationDestination() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: string; input: UpsertNotificationDestinationInput }) =>
      api.upsertNotificationDestination(id, input),
    onSuccess: (settings) => {
      client.setQueryData(queryKeys.notificationDestinations, settings);
      void client.invalidateQueries({ queryKey: queryKeys.health });
    },
  });
}

export function useDeleteNotificationDestination() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.deleteNotificationDestination(id),
    onSuccess: (settings) => {
      client.setQueryData(queryKeys.notificationDestinations, settings);
      void client.invalidateQueries({ queryKey: queryKeys.health });
    },
  });
}

export function useTestNotificationDestination() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.testNotificationDestination(id),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.notifications });
      void client.invalidateQueries({ queryKey: queryKeys.activity });
    },
  });
}
