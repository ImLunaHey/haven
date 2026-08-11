import { cleanup, render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useThreadNetworkQuery } from "../queries/useThreadNetworkQuery";
import ThreadNetworkPanel from "./ThreadNetworkPanel";

vi.mock("../queries/useThreadNetworkQuery", () => ({ useThreadNetworkQuery: vi.fn() }));

describe("ThreadNetworkPanel", () => {
  afterEach(cleanup);

  it("renders live router identity without a manual refresh action", () => {
    vi.mocked(useThreadNetworkQuery).mockReturnValue({ isPending: false, isError: false, data: { enabled: true, state: "connected", detail: "3 routers", last_scan_at: "2026-08-11T17:00:00Z", routers: [{ id: "thread:AABB", name: "Lounge room", vendor: "Apple", model: "BorderRouter", hostname: "Lounge-room.local", addresses: ["10.0.0.20", "fd00::20"], port: 49153, network_name: "MyHome", extended_pan_id: "1020304050607080", thread_version: "1.3.0", protocol_version: "1", border_agent_id: null, extended_address: "AABB", domain_name: "DefaultDomain", state_bitmap: 3456 }] } } as unknown as ReturnType<typeof useThreadNetworkQuery>);
    render(<MemoryRouter><ThreadNetworkPanel /></MemoryRouter>);

    expect(screen.getByRole("heading", { name: "Thread mesh" })).toBeInTheDocument();
    expect(screen.getByText("Apple BorderRouter")).toBeInTheDocument();
    expect(screen.getAllByText("MyHome")).toHaveLength(2);
    expect(screen.queryByRole("button", { name: /refresh|scan/i })).not.toBeInTheDocument();
  });

  it("offers setup when Thread discovery is disabled", () => {
    vi.mocked(useThreadNetworkQuery).mockReturnValue({ isPending: false, isError: false, data: { enabled: false, state: "disabled", detail: "Disabled", routers: [], last_scan_at: null } } as unknown as ReturnType<typeof useThreadNetworkQuery>);
    render(<MemoryRouter><ThreadNetworkPanel /></MemoryRouter>);

    expect(screen.getByRole("link", { name: /Set up/ })).toHaveAttribute("href", "/settings");
  });
});
