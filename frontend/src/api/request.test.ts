import { afterEach, expect, it, vi } from "vitest";
import { request } from "./request";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("reports the method, endpoint, status, and response detail", async () => {
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue({
    ok: false,
    status: 403,
    statusText: "Forbidden",
    text: async () => "household owner access required",
  } as Response));

  await expect(request("/api/integrations/settings")).rejects.toThrow(
    "GET /api/integrations/settings failed (403 Forbidden): household owner access required",
  );
});

it("keeps status context when an error response has no body", async () => {
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue({
    ok: false,
    status: 401,
    statusText: "Unauthorized",
    text: async () => "",
  } as Response));

  await expect(request("/api/integrations/settings", { method: "put" })).rejects.toThrow(
    "PUT /api/integrations/settings failed (401 Unauthorized)",
  );
});
