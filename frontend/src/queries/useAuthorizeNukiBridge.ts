import { useMutation } from "@tanstack/react-query";
import { api } from "../api";

export function useAuthorizeNukiBridge() {
  return useMutation({ mutationFn: (input: Parameters<typeof api.authorizeNukiBridge>[0]) => api.authorizeNukiBridge(input) });
}
