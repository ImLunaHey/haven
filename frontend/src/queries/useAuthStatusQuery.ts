import { authClient } from "../authClient";
import type { AuthStatus } from "../types";

const DEVELOPMENT_USER_ID = "00000000-0000-0000-0000-000000000000";

type SessionUser = {
  id: string;
  name: string;
  username?: string | null;
  role?: string | null;
};

export function authStatusFromSession(
  session: { user: SessionUser } | null,
): AuthStatus {
  if (!session) {
    return { enabled: true, authenticated: false, user: null };
  }
  const role = session.user.role;
  return {
    enabled: session.user.id !== DEVELOPMENT_USER_ID,
    authenticated: true,
    user: {
      username: session.user.username ?? session.user.id,
      name: session.user.name,
      role: role === "owner" || role === "member" ? role : "viewer",
    },
  };
}

export function useAuthStatusQuery() {
  const session = authClient.useSession();
  return {
    data: session.isPending
      ? undefined
      : authStatusFromSession(session.data as { user: SessionUser } | null),
    error: session.error,
    isError: session.error !== null,
    isPending: session.isPending,
    refetch: session.refetch,
  };
}
