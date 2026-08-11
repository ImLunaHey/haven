import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useCreateUpnpPortMapping } from "../queries/useCreateUpnpPortMapping";
import type { UpnpGateway } from "../types";
import UpnpPortMappingDialog from "./UpnpPortMappingDialog";

vi.mock("../queries/useCreateUpnpPortMapping", () => ({ useCreateUpnpPortMapping: vi.fn() }));

const gateway: UpnpGateway = {
  id: "upnp:gateway",
  name: "Fibre Gateway",
  manufacturer: "Example",
  model: "Router",
  external_address: "203.0.113.2",
  local_address: "10.0.0.5",
  mappings: [],
  mappings_truncated: false,
  error: null,
};

describe("UpnpPortMappingDialog", () => {
  afterEach(cleanup);

  it("authors a bounded local mapping through the mutation hook", async () => {
    const mutate = vi.fn();
    vi.mocked(useCreateUpnpPortMapping).mockReturnValue({ mutate, isPending: false, isError: false } as unknown as ReturnType<typeof useCreateUpnpPortMapping>);
    render(<UpnpPortMappingDialog gateway={gateway} onClose={vi.fn()} />);

    await userEvent.clear(screen.getByLabelText("Mapping name"));
    await userEvent.type(screen.getByLabelText("Mapping name"), "Jellyfin");
    await userEvent.click(screen.getByRole("button", { name: "udp" }));
    await userEvent.click(screen.getByRole("button", { name: "Open port" }));

    expect(mutate).toHaveBeenCalledWith({
      gatewayId: "upnp:gateway",
      input: {
        remote_host: null,
        external_port: 8096,
        protocol: "udp",
        internal_port: 8096,
        internal_client: "10.0.0.5",
        enabled: true,
        description: "Jellyfin",
        lease_seconds: 0,
      },
    }, expect.objectContaining({ onSuccess: expect.any(Function) }));
  });

  it("does not submit an invalid public port", async () => {
    const mutate = vi.fn();
    vi.mocked(useCreateUpnpPortMapping).mockReturnValue({ mutate, isPending: false, isError: false } as unknown as ReturnType<typeof useCreateUpnpPortMapping>);
    render(<UpnpPortMappingDialog gateway={gateway} onClose={vi.fn()} />);
    await userEvent.clear(screen.getByLabelText("Public port"));
    expect(screen.getByRole("button", { name: "Open port" })).toBeDisabled();
    expect(mutate).not.toHaveBeenCalled();
  });
});
