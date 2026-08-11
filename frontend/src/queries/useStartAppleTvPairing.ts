import { useMutation } from "@tanstack/react-query";
import { api } from "../api";
import type { AppleTvPairStartInput } from "../types";

export function useStartAppleTvPairing() {
  return useMutation({
    mutationFn: (input: AppleTvPairStartInput) => api.startAppleTvPairing(input),
  });
}
