import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpdateNotificationPolicyInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useNotificationPolicyQuery() {
  return useQuery({
    queryKey: queryKeys.notificationPolicy,
    queryFn: api.notificationPolicy,
  });
}

export function useUpdateNotificationPolicy() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: UpdateNotificationPolicyInput) => api.updateNotificationPolicy(input),
    onSuccess: (settings) => {
      client.setQueryData(queryKeys.notificationPolicy, settings);
    },
  });
}
