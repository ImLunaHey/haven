import { useMutation } from "@tanstack/react-query";
import { api } from "../api";

export function useExportZWaveBackup() {
  return useMutation({
    mutationFn: api.exportZWaveBackup,
    onSuccess: (blob) => {
      const url = URL.createObjectURL(blob);
      const anchor = document.createElement("a");
      anchor.href = url;
      anchor.download = `haven-zwave-${new Date().toISOString().slice(0, 10)}.json`;
      anchor.click();
      URL.revokeObjectURL(url);
    },
  });
}
