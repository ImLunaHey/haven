import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { IssueGuestGrantInput } from "../api/access";
import { authClient } from "../authClient";
import { queryKeys } from "./queryKeys";

export type AdminUser = {
  id: string;
  name: string;
  email: string;
  username?: string | null;
  role?: string | null;
  isAnonymous?: boolean | null;
  banned?: boolean | null;
  banReason?: string | null;
  banExpires?: Date | string | null;
  createdAt: Date | string;
  updatedAt: Date | string;
};

export type AdminSession = {
  id: string;
  token: string;
  userId: string;
  expiresAt: Date | string;
  createdAt: Date | string;
  updatedAt: Date | string;
  ipAddress?: string | null;
  userAgent?: string | null;
  impersonatedBy?: string | null;
};

type AdminUsersResponse = {
  users: AdminUser[];
  total: number;
  limit?: number;
  offset?: number;
};

function resultError(error: { message?: string } | null | undefined, fallback: string) {
  if (error) throw new Error(error.message ?? fallback);
}

export function useAdminUsersQuery() {
  return useQuery({
    queryKey: queryKeys.adminUsers,
    queryFn: async () => {
      const result = await authClient.admin.listUsers({ query: { limit: 100, offset: 0 } });
      resultError(result.error, "Users could not be loaded");
      return result.data as AdminUsersResponse;
    },
  });
}

export function useSetUserRole() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({ userId, role }: { userId: string; role: string }) => {
      // Better Auth's default client types name its built-in roles user/admin; the
      // compatible Rust server intentionally exposes Haven's owner/member/viewer roles.
      const result = await authClient.admin.setRole({ userId, role: role as "user" | "admin" });
      resultError(result.error, "Role could not be changed");
      return result.data;
    },
    onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.adminUsers }),
  });
}

export function useSetUserBan() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({ userId, banned }: { userId: string; banned: boolean }) => {
      const result = banned
        ? await authClient.admin.banUser({ userId, banReason: "Disabled by a Haven owner" })
        : await authClient.admin.unbanUser({ userId });
      resultError(result.error, banned ? "Account could not be disabled" : "Account could not be enabled");
      return result.data;
    },
    onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.adminUsers }),
  });
}

export function useImpersonateUser() {
  return useMutation({
    mutationFn: async (userId: string) => {
      const result = await authClient.admin.impersonateUser({ userId });
      resultError(result.error, "Impersonation could not be started");
      return result.data;
    },
    onSuccess: () => window.location.assign("/"),
  });
}

export async function listUserSessions(userId: string): Promise<AdminSession[]> {
  const result = await authClient.admin.listUserSessions({ userId });
  resultError(result.error, "Sessions could not be loaded");
  return (result.data as { sessions: AdminSession[] }).sessions;
}

export async function revokeUserSession(sessionToken: string) {
  const result = await authClient.admin.revokeUserSession({ sessionToken });
  resultError(result.error, "Session could not be revoked");
}

export function useGuestGrantsQuery() {
  return useQuery({
    queryKey: queryKeys.guestGrants,
    queryFn: async () => (await api.guestGrants()).grants,
  });
}

export function useIssueGuestGrant() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: IssueGuestGrantInput) => api.issueGuestGrant(input),
    onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.guestGrants }),
  });
}

export function useRevokeGuestGrant() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (grantId: string) => api.revokeGuestGrant(grantId),
    onSuccess: async () => {
      await client.invalidateQueries({ queryKey: queryKeys.guestGrants });
      await client.invalidateQueries({ queryKey: queryKeys.accessAudit });
    },
  });
}

export function useAccessAuditQuery() {
  return useQuery({
    queryKey: queryKeys.accessAudit,
    queryFn: async () => (await api.auditEvents()).events,
  });
}
