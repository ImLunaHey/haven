import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useDeleteUpnpPortMapping } from "../queries/useDeleteUpnpPortMapping";
import type { UpnpPortMapping } from "../types";
import UpnpPortMappingTable from "./UpnpPortMappingTable";

vi.mock("../queries/useDeleteUpnpPortMapping", () => ({ useDeleteUpnpPortMapping: vi.fn() }));

const mapping: UpnpPortMapping = {
  remote_host: null,
  external_port: 8096,
  protocol: "tcp",
  internal_port: 8096,
  internal_client: "10.0.0.20",
  enabled: true,
  description: "Jellyfin",
  lease_seconds: 0,
};

describe("UpnpPortMappingTable", () => {
  afterEach(cleanup);

  it("uses the TanStack table surface and confirms destructive removal", async () => {
    const mutate = vi.fn();
    vi.mocked(useDeleteUpnpPortMapping).mockReturnValue({ mutate, isPending: false, isError: false } as unknown as ReturnType<typeof useDeleteUpnpPortMapping>);
    render(<UpnpPortMappingTable canManage gatewayId="upnp:gateway" mappings={[mapping]} />);
    expect(screen.getByRole("table", { name: "Gateway port mappings" })).toBeInTheDocument();
    expect(screen.getAllByText("Jellyfin").length).toBeGreaterThan(0);

    await userEvent.click(screen.getAllByRole("button", { name: "Close TCP port 8096" })[0]);
    await userEvent.click(screen.getAllByRole("button", { name: "Confirm closing TCP port 8096" })[0]);
    expect(mutate).toHaveBeenCalledWith({
      gatewayId: "upnp:gateway",
      input: { remote_host: null, external_port: 8096, protocol: "tcp" },
    }, expect.objectContaining({ onSuccess: expect.any(Function) }));
  });

  it("hides firewall controls from non-owners", () => {
    vi.mocked(useDeleteUpnpPortMapping).mockReturnValue({ mutate: vi.fn(), isPending: false, isError: false } as unknown as ReturnType<typeof useDeleteUpnpPortMapping>);
    render(<UpnpPortMappingTable canManage={false} gatewayId="upnp:gateway" mappings={[mapping]} />);
    expect(screen.queryByRole("button", { name: "Close TCP port 8096" })).not.toBeInTheDocument();
  });
});
