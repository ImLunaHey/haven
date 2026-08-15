import { describe, expect, it } from "vitest";
import { authStatusFromSession } from "./useAuthStatusQuery";

describe("authStatusFromSession", () => {
  it("maps an official Better Auth session into Haven's authorization view", () => {
    expect(
      authStatusFromSession({
        user: { id: "user-id", username: "luna", name: "Luna", role: "owner" },
      }),
    ).toEqual({
      enabled: true,
      authenticated: true,
      user: { username: "luna", name: "Luna", role: "owner" },
    });
  });

  it("recognizes the explicit local development session", () => {
    const status = authStatusFromSession({
      user: {
        id: "00000000-0000-0000-0000-000000000000",
        username: "local",
        name: "Local Haven",
        role: "owner",
      },
    });
    expect(status.enabled).toBe(false);
    expect(status.authenticated).toBe(true);
  });
});
