import { request } from "./request";

export type GuestGrant = {
  id: string;
  label: string;
  permissions: string[];
  resource_scopes: string[];
  valid_from: string;
  expires_at: string;
  max_uses: number | null;
  uses: number;
  created_by: string;
  revoked_at: string | null;
  created_at: string;
};

export type AuditEvent = {
  id: string;
  actor_user_id: string | null;
  subject_user_id: string | null;
  action: string;
  target: string | null;
  metadata: Record<string, unknown>;
  created_at: string;
};

export type IssueGuestGrantInput = {
  label: string;
  permissions: string[];
  resourceScopes: string[];
  expiresAt: string;
  maxUses: number | null;
};

export const accessApi = {
  async guestGrants() {
    return request<{ grants: GuestGrant[] }>("/api/auth/guest-grants");
  },
  async issueGuestGrant(input: IssueGuestGrantInput) {
    return request<{ grant: GuestGrant; token: string }>("/api/auth/guest-grants", {
      method: "POST",
      body: JSON.stringify(input),
    });
  },
  async revokeGuestGrant(grantId: string) {
    return request<{ success: boolean }>("/api/auth/guest-grants/revoke", {
      method: "POST",
      body: JSON.stringify({ grantId }),
    });
  },
  async auditEvents(limit = 100) {
    return request<{ events: AuditEvent[] }>(`/api/auth/access/audit?limit=${limit}`);
  },
};
