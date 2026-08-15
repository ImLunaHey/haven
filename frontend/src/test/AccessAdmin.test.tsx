import "./componentTestHarness";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import Shell from "../Shell";
import AdminPage from "../pages/AdminPage";
import ProfilePage from "../pages/ProfilePage";
import { authClient } from "../authClient";
import { wrap } from "./componentTestHarness";

describe("profile and access administration", () => {
  const mockHouseholdAccounts = () => vi.mocked(authClient.admin.listUsers).mockResolvedValue({
    data: {
      users: [
        { id: "00000000-0000-0000-0000-000000000000", name: "Luna", email: "luna@users.localhost", username: "luna", role: "owner", createdAt: new Date(), updatedAt: new Date() },
        { id: "casey", name: "Casey", email: "casey@users.localhost", username: "casey", role: "viewer", createdAt: new Date(), updatedAt: new Date() },
        { id: "guest", name: "Guest", email: "guest@users.localhost", isAnonymous: true, role: "guest", createdAt: new Date(), updatedAt: new Date() },
      ],
      total: 3,
    },
    error: null,
  } as never);

  it("links the sidebar identity to a dedicated profile and shows owner administration", async () => {
    wrap(<Shell />);
    const profileLinks = await screen.findAllByRole("link", { name: "Open profile" });
    expect(profileLinks[0]).toHaveAttribute("href", "/profile");
    expect(screen.getByRole("link", { name: "Admin" })).toHaveAttribute("href", "/admin");
  });

  it("keeps personal security on the profile page", () => {
    wrap(<ProfilePage />, "/profile");
    expect(screen.getByRole("heading", { name: "Profile" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Passkey MFA" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Sign out" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Change password" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Signed-in devices" })).toBeInTheDocument();
  });

  it("changes a password through the official Better Auth client", async () => {
    wrap(<ProfilePage />, "/profile");
    await userEvent.click(screen.getByRole("button", { name: "Change password" }));
    await userEvent.type(screen.getByLabelText("Current password"), "password");
    await userEvent.type(screen.getByLabelText("New password"), "new-password");
    await userEvent.type(screen.getByLabelText("Confirm new password"), "new-password");
    await userEvent.click(screen.getAllByRole("button", { name: "Change password" })[1]);
    await waitFor(() => expect(authClient.changePassword).toHaveBeenCalledWith({ currentPassword: "password", newPassword: "new-password", revokeOtherSessions: true }));
    expect(await screen.findByText("Password changed")).toBeInTheDocument();
  });

  it("lists sessions and signs out other devices through Better Auth", async () => {
    vi.mocked(authClient.listSessions).mockResolvedValue({ data: [
      { id: "current-session", token: "current-session", userId: "user-id", userAgent: "Firefox", ipAddress: "100.64.0.1", createdAt: new Date(), updatedAt: new Date(), expiresAt: new Date(Date.now() + 3_600_000) },
      { id: "other-session", token: "other-session", userId: "user-id", userAgent: "Safari on iPhone", ipAddress: "100.64.0.2", createdAt: new Date(), updatedAt: new Date(), expiresAt: new Date(Date.now() + 3_600_000) },
    ], error: null } as never);
    wrap(<ProfilePage />, "/profile");
    await userEvent.click(screen.getByRole("button", { name: "Signed-in devices" }));
    expect(await screen.findByText("Firefox (this device)")).toBeInTheDocument();
    expect(screen.getByText("Safari on iPhone")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Sign out all other devices" }));
    await waitFor(() => expect(authClient.revokeOtherSessions).toHaveBeenCalledOnce());
  });

  it("renames and removes passkeys through the official passkey client", async () => {
    const passkey = { id: "passkey-id", name: "Firefox", publicKey: "key", userId: "user-id", credentialID: "credential", counter: 0, deviceType: "singleDevice", backedUp: false, createdAt: new Date() };
    vi.mocked(authClient.useListPasskeys).mockReturnValue({ data: [passkey], error: null, isPending: false, refetch: vi.fn() } as never);
    const view = wrap(<ProfilePage />, "/profile");
    await userEvent.click(screen.getByRole("button", { name: /Firefox/ }));
    await userEvent.clear(screen.getByLabelText("Passkey name"));
    await userEvent.type(screen.getByLabelText("Passkey name"), "Laptop passkey");
    await userEvent.click(screen.getByRole("button", { name: "Save name" }));
    await waitFor(() => expect(authClient.passkey.updatePasskey).toHaveBeenCalledWith({ id: "passkey-id", name: "Laptop passkey" }));

    view.unmount();
    wrap(<ProfilePage />, "/profile");
    await userEvent.click(screen.getByRole("button", { name: /Firefox/ }));
    await userEvent.click(screen.getByRole("button", { name: "Remove passkey" }));
    await userEvent.click(screen.getByRole("button", { name: "Confirm remove passkey" }));
    await waitFor(() => expect(authClient.passkey.deletePasskey).toHaveBeenCalledWith({ id: "passkey-id" }));
  });

  it("generates one-time recovery codes through the official two-factor client", async () => {
    const passkey = { id: "passkey-id", name: "Firefox", publicKey: "key", userId: "user-id", credentialID: "credential", counter: 0, deviceType: "singleDevice", backedUp: false, createdAt: new Date() };
    vi.mocked(authClient.useListPasskeys).mockReturnValue({ data: [passkey], error: null, isPending: false, refetch: vi.fn() } as never);
    vi.mocked(authClient.twoFactor.generateBackupCodes).mockResolvedValue({ data: { status: true, backupCodes: ["ABCDE-12345", "FGHIJ-67890"] }, error: null } as never);
    wrap(<ProfilePage />, "/profile");
    await userEvent.click(screen.getByRole("button", { name: "Recovery codes" }));
    await userEvent.type(screen.getByLabelText("Current password"), "password");
    await userEvent.click(screen.getByRole("button", { name: "Generate recovery codes" }));
    await waitFor(() => expect(authClient.twoFactor.generateBackupCodes).toHaveBeenCalledWith({ password: "password" }));
    expect(await screen.findByText("ABCDE-12345")).toBeInTheDocument();
    expect(screen.getByText(/Haven cannot show them again/)).toBeInTheDocument();
  });

  it("explains that an insecure address prevents passkey enrollment", async () => {
    wrap(<ProfilePage />, "/profile");
    await userEvent.click(screen.getByRole("button", { name: "Add passkey" }));
    expect(screen.getAllByText("Passkeys are unavailable on this address. Open Haven over HTTPS or from localhost.")).toHaveLength(2);
    expect(authClient.passkey.addPasskey).not.toHaveBeenCalled();
  });

  it("uses the official Better Auth admin client to change a role", async () => {
    mockHouseholdAccounts();
    wrap(<AdminPage />, "/admin");
    expect(await screen.findByRole("heading", { name: "Household accounts" })).toBeInTheDocument();
    expect(await screen.findByText("2 accounts")).toBeInTheDocument();
    await userEvent.selectOptions(await screen.findByLabelText("Role for Casey"), "member");
    await waitFor(() => expect(authClient.admin.setRole).toHaveBeenCalledWith({ userId: "casey", role: "member" }));
  });

  it("offers passkey step-up when the admin verification window expires", async () => {
    mockHouseholdAccounts();
    const refetch = vi.fn();
    vi.mocked(authClient.useSession).mockReturnValue({
      data: {
        user: { id: "user-id", name: "Luna", role: "owner" },
        session: { id: "current-session", assurance: "password_and_passkey", stepUpRequired: true },
      },
      error: null,
      isPending: false,
      refetch,
    } as never);
    wrap(<AdminPage />, "/admin");
    await userEvent.click(await screen.findByRole("button", { name: "Verify admin actions" }));
    await waitFor(() => expect(authClient.signIn.passkey).toHaveBeenCalledOnce());
    expect(refetch).toHaveBeenCalledOnce();
  });

  it("creates a household account through the official Better Auth admin client", async () => {
    mockHouseholdAccounts();
    wrap(<AdminPage />, "/admin");
    await userEvent.click(await screen.findByRole("button", { name: "Add account" }));
    await userEvent.type(screen.getByLabelText("Display name"), "Morgan");
    await userEvent.type(screen.getByLabelText("Username"), "morgan");
    await userEvent.type(screen.getByLabelText("Temporary password"), "initial-password");
    await userEvent.type(screen.getByLabelText("Confirm password"), "initial-password");
    await userEvent.selectOptions(screen.getByLabelText("Role"), "member");
    await userEvent.click(screen.getByRole("button", { name: "Create account" }));
    await waitFor(() => expect(authClient.admin.createUser).toHaveBeenCalledWith({
      name: "Morgan",
      email: "morgan@users.localhost",
      password: "initial-password",
      role: "member",
      data: { username: "morgan" },
    }));
    expect(await screen.findByText("Account created")).toBeInTheDocument();
  });

  it("resets another account password and signs out its sessions", async () => {
    mockHouseholdAccounts();
    wrap(<AdminPage />, "/admin");
    await userEvent.click(await screen.findByRole("button", { name: "Manage Casey" }));
    await userEvent.type(screen.getByLabelText("New password"), "replacement-password");
    await userEvent.type(screen.getByLabelText("Confirm new password"), "replacement-password");
    await userEvent.click(screen.getByRole("button", { name: "Reset password" }));
    await waitFor(() => expect(authClient.admin.setUserPassword).toHaveBeenCalledWith({ userId: "casey", newPassword: "replacement-password" }));
    expect(await screen.findByText(/Password reset/)).toBeInTheDocument();
  });

  it("requires confirmation before removing another household account", async () => {
    mockHouseholdAccounts();
    wrap(<AdminPage />, "/admin");
    expect(await screen.findByText("Luna (you)")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Manage Luna" })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Manage Casey" }));
    await userEvent.click(screen.getByRole("button", { name: "Remove account" }));
    expect(authClient.admin.removeUser).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: "Confirm remove Casey" }));
    await waitFor(() => expect(authClient.admin.removeUser).toHaveBeenCalledWith({ userId: "casey" }));
  });
});
