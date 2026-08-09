import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useRunDeviceCertification() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (deviceId: string) => api.runDeviceCertification(deviceId),
    onSuccess: (certification) => {
      client.setQueryData(queryKeys.deviceCertification(certification.device_id), certification);
      void client.invalidateQueries({ queryKey: queryKeys.certifications });
      void client.invalidateQueries({ queryKey: queryKeys.activity });
      void client.invalidateQueries({ queryKey: queryKeys.deviceDetail(certification.device_id) });
    },
  });
}
