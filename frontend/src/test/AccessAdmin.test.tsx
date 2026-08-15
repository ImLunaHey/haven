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
  });

  it("explains that an insecure address prevents passkey enrollment", async () => {
    wrap(<ProfilePage />, "/profile");
    await userEvent.click(screen.getByRole("button", { name: "Add passkey" }));
    expect(screen.getAllByText("Passkeys are unavailable on this address. Open Haven over HTTPS or from localhost.")).toHaveLength(2);
    expect(authClient.passkey.addPasskey).not.toHaveBeenCalled();
  });

  it("uses the official Better Auth admin client to change a role", async () => {
    vi.mocked(authClient.admin.listUsers).mockResolvedValue({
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
    wrap(<AdminPage />, "/admin");
    expect(await screen.findByRole("heading", { name: "Household accounts" })).toBeInTheDocument();
    expect(await screen.findByText("2 accounts")).toBeInTheDocument();
    await userEvent.selectOptions(await screen.findByLabelText("Role for Casey"), "member");
    await waitFor(() => expect(authClient.admin.setRole).toHaveBeenCalledWith({ userId: "casey", role: "member" }));
  });
});
