import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import ProtectDiagnosticsPanel from "../components/ProtectDiagnosticsPanel";

vi.mock("../api", () => ({ api: { protectDiagnostics: vi.fn() } }));

describe("ProtectDiagnosticsPanel", () => {
  afterEach(cleanup);
  beforeEach(() => vi.mocked(api.protectDiagnostics).mockReset().mockResolvedValue({ enabled: true, status: "connected", camera_count: 1, online_camera_count: 1, live_view_available: true, event_timeline_available: true, management_access: "denied", detail: "Grant camera-management permission." }));

  it("separates working live access from denied management permission", async () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(<QueryClientProvider client={client}><ProtectDiagnosticsPanel /></QueryClientProvider>);
    expect(await screen.findByText("Grant camera-management permission.")).toBeInTheDocument();
    expect(screen.getByText("Live view")).toBeInTheDocument();
    expect(screen.getByText("Management denied")).toBeInTheDocument();
  });
});
