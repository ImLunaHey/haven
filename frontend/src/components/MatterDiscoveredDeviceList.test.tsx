import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { MatterCommissionableNode } from "../types";
import MatterDiscoveredDeviceList from "./MatterDiscoveredDeviceList";

const candidate: MatterCommissionableNode = {
  id: "socket._matterc._udp.local.",
  name: "Office Socket",
  discriminator: 3840,
  vendor_id: 4476,
  product_id: 4096,
  device_type: 266,
  commissioning_mode: 2,
  addresses: ["fd00::20"],
  port: 5540,
  discovered_at: "2026-08-11T16:00:00Z",
  expires_at: "2026-08-11T16:00:30Z",
};

describe("MatterDiscoveredDeviceList", () => {
  afterEach(cleanup);

  it("selects a discovered device without exposing network addresses", async () => {
    const onSelect = vi.fn();
    render(<MatterDiscoveredDeviceList candidates={[candidate]} error={false} isSearching={false} onSelect={onSelect} selectedId={null} />);
    await userEvent.click(screen.getByRole("button", { name: /Office Socket/ }));
    expect(onSelect).toHaveBeenCalledWith(candidate);
    expect(screen.queryByText("fd00::20")).not.toBeInTheDocument();
  });

  it("explains that empty discovery retries automatically", () => {
    render(<MatterDiscoveredDeviceList candidates={[]} error={false} isSearching={false} onSelect={vi.fn()} selectedId={null} />);
    expect(screen.getByText(/keeps checking automatically/i)).toBeInTheDocument();
  });
});
