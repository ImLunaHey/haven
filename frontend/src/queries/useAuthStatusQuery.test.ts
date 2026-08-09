import { describe, expect, it } from "vitest";
import { authStatusRefetchInterval } from "./useAuthStatusQuery";

describe("authStatusRefetchInterval", () => {
  it("retries periodically while the local backend is unavailable", () => {
    expect(authStatusRefetchInterval({ state: { status: "error" } })).toBe(2_000);
  });

  it("stops periodic requests after the backend responds", () => {
    expect(authStatusRefetchInterval({ state: { status: "success" } })).toBe(false);
    expect(authStatusRefetchInterval({ state: { status: "pending" } })).toBe(false);
  });
});
