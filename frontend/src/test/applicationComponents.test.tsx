import "./componentTestHarness";
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import App from "../App";
import Shell from "../Shell";
import { api } from "../api";
import { authClient } from "../authClient";
import { wrap } from "./componentTestHarness";
describe("application components", () => {
  it("shows LoginPage before requesting protected home data", async () => {
    vi.mocked(authClient.useSession).mockReturnValueOnce({
      data: null,
      error: null,
      isPending: false,
      refetch: vi.fn(),
    } as never);
    wrap(<Shell />);
    expect(await screen.findByRole("heading", { name: "Welcome home" })).toBeInTheDocument();
    expect(api.home).not.toHaveBeenCalled();
  });
  it("renders Shell from query data", async () => {
    wrap(<Shell />);
    expect(await screen.findByText(/Good (morning|afternoon|evening)/)).toBeInTheDocument();
  });
  it("locks the application to password change for temporary credentials", async () => {
    vi.mocked(authClient.useSession).mockReturnValue({
      data: {
        user: {
          id: "user-id",
          username: "luna",
          name: "Luna",
          role: "owner",
          mustChangePassword: true,
        },
        session: { id: "current-session", assurance: "password_and_passkey" },
      },
      error: null,
      isPending: false,
      refetch: vi.fn(),
    } as never);
    wrap(<Shell />);
    expect(await screen.findByRole("heading", { name: "Choose a private password" })).toBeInTheDocument();
    expect(api.home).not.toHaveBeenCalled();
  });
  it("renders App", async () => {
    render(<App />);
    expect(await screen.findByText(/Good (morning|afternoon|evening)/)).toBeInTheDocument();
  });
});
