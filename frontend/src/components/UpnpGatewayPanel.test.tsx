import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { DialogManagerProvider } from "@lucid-softworks/dialog-manager";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useAuthStatusQuery } from "../queries/useAuthStatusQuery";
import { useUpnpGatewaysQuery } from "../queries/useUpnpGatewaysQuery";
import UpnpGatewayPanel from "./UpnpGatewayPanel";

vi.mock("../queries/useAuthStatusQuery", () => ({ useAuthStatusQuery: vi.fn() }));
vi.mock("../queries/useUpnpGatewaysQuery", () => ({ useUpnpGatewaysQuery: vi.fn() }));
vi.mock("./UpnpPortMappingTable", () => ({ default: ({ mappings }: { mappings: unknown[] }) => <div>{mappings.length} mapping table</div> }));
vi.mock("./UpnpPortMappingDialog", () => ({ default: ({ gateway }: { gateway: { name: string } }) => <div role="dialog">Open on {gateway.name}</div> }));

describe("UpnpGatewayPanel", () => {
  afterEach(cleanup);

  it("offers setup instead of a manual refresh when IGD is disabled", () => {
    vi.mocked(useAuthStatusQuery).mockReturnValue({ data: { enabled: false, authenticated: true, user: null } } as ReturnType<typeof useAuthStatusQuery>);
    vi.mocked(useUpnpGatewaysQuery).mockReturnValue({ isPending: false, isError: false, data: { status: "disabled", gateways: [] } } as unknown as ReturnType<typeof useUpnpGatewaysQuery>);
    render(<MemoryRouter><DialogManagerProvider><UpnpGatewayPanel /></DialogManagerProvider></MemoryRouter>);
    expect(screen.getByRole("link", { name: /Set up/ })).toHaveAttribute("href", "/settings");
    expect(screen.queryByRole("button", { name: /refresh/i })).not.toBeInTheDocument();
  });

  it("renders authoritative gateway state and opens the mapping workflow for owners", async () => {
    vi.mocked(useAuthStatusQuery).mockReturnValue({ data: { enabled: true, authenticated: true, user: { username: "luna", name: "Luna", role: "owner" } } } as ReturnType<typeof useAuthStatusQuery>);
    vi.mocked(useUpnpGatewaysQuery).mockReturnValue({ isPending: false, isError: false, data: { status: "connected", gateways: [{ id: "upnp:gateway", name: "Fibre Gateway", manufacturer: "Example", model: "Router", external_address: "203.0.113.2", local_address: "10.0.0.5", mappings: [{ remote_host: null, external_port: 8096, protocol: "tcp", internal_port: 8096, internal_client: "10.0.0.20", enabled: true, description: "Jellyfin", lease_seconds: 0 }], mappings_truncated: false, error: null }] } } as unknown as ReturnType<typeof useUpnpGatewaysQuery>);
    render(<MemoryRouter><DialogManagerProvider><UpnpGatewayPanel /></DialogManagerProvider></MemoryRouter>);
    expect(screen.getByText("203.0.113.2 · 1 mapping")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Open port" }));
    expect(screen.getByRole("dialog", { name: "Open a port on Fibre Gateway" })).toHaveTextContent("Open on Fibre Gateway");
  });
});
