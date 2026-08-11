import { useMutation } from "@tanstack/react-query";
import { api } from "../api";
import type { HueRegistrationInput } from "../types";

export function useRegisterHueBridge() {
  return useMutation({
    mutationFn: (input: HueRegistrationInput) => api.registerHueBridge(input),
  });
}
