import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { MatterCommissionableNode, MatterCommissioningStatus } from "../types";
import MatterCommissioningForm from "./MatterCommissioningForm";

const status: MatterCommissioningStatus = {
  enabled: true,
  state: "ready",
  detail: "ready",
  commissioned_nodes: [],
  production_attestation: true,
  supports_ip: true,
  supports_ble: true,
  thread_credentials_configured: true,
  wifi_credentials_configured: false,
  live_subscriptions: 0,
  required_subscriptions: 0,
  recording_healthy: true,
};
const candidate: MatterCommissionableNode = {
  id: "socket._matterc._udp.local.", name: "Office Socket", discriminator: 3840,
  vendor_id: 4476, product_id: 4096, device_type: 266, commissioning_mode: 2,
  addresses: ["10.0.0.50"], port: 5540,
  discovered_at: "2026-08-11T16:00:00Z", expires_at: "2026-08-11T16:00:30Z",
};

describe("MatterCommissioningForm", () => {
  afterEach(cleanup);

  it("uses a discovered device's friendly name and commissions through its typed callback", async () => {
    const onCommission = vi.fn();
    render(<MatterCommissioningForm candidates={[candidate]} discoveryError={false} isCommissioning={false} isDiscovering={false} onCommission={onCommission} status={status} />);
    await userEvent.click(screen.getByRole("button", { name: /Office Socket/ }));
    expect(screen.getByLabelText("Device name")).toHaveValue("Office Socket");
    await userEvent.type(screen.getByLabelText("QR or manual pairing code"), "1234-567-8901");
    await userEvent.click(screen.getByRole("button", { name: "Add device" }));
    expect(onCommission).toHaveBeenCalledWith({ setup_code: "1234-567-8901", label: "Office Socket", transport: "ip" });
  });

  it("only offers network transports that are configured", () => {
    render(<MatterCommissioningForm candidates={[]} discoveryError={false} isCommissioning={false} isDiscovering={false} onCommission={vi.fn()} status={status} />);
    expect(screen.getByRole("option", { name: /New Thread device/ })).toBeInTheDocument();
    expect(screen.queryByRole("option", { name: /New Wi-Fi device/ })).not.toBeInTheDocument();
  });
});
