import { useMutation } from "@tanstack/react-query";
import { api } from "../api";

export function useExportBackup() {
  return useMutation({
    mutationFn: () => api.exportBackup(),
    onSuccess: (blob) => {
      const url = URL.createObjectURL(blob);
      const link = document.createElement("a");
      link.href = url;
      link.download = `haven-backup-${new Date().toISOString().slice(0, 10)}.json`;
      link.click();
      URL.revokeObjectURL(url);
    },
  });
}
