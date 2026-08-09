import { useMutation } from "@tanstack/react-query";
import { api } from "../api";

export function useExportZigbeeBackup() {
  return useMutation({ mutationFn: api.exportZigbeeBackup });
}
