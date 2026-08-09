import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useCertificationsQuery() {
  return useQuery({
    queryKey: queryKeys.certifications,
    queryFn: api.certifications,
  });
}
