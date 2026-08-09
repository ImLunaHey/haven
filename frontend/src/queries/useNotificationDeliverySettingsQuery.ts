import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useNotificationDeliverySettingsQuery() {
  return useQuery({ queryKey: queryKeys.notificationDelivery, queryFn: api.notificationDeliverySettings });
}
