import "../test/componentTestHarness";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import { cap, light, wrap } from "../test/componentTestHarness";
import type { Device } from "../types";
import DeviceCapabilityControl from "./DeviceCapabilityControl";
import DeviceRow from "./DeviceRow";
import DeviceSettingsPanel from "./DeviceSettingsPanel";

const socket: Device = {
  ...light,
  id: "office-socket",
  name: "Office Socket 1",
  metadata: { ...light.metadata, control_policy: "controllable" },
  capabilities: [cap("relay", "switch", true, undefined, true)],
};

it("renames a device and saves its control policy", async () => {
  vi.mocked(api.updateDevice).mockResolvedValue({ ...socket, name: "Office desk" });
  vi.mocked(api.updateDeviceControlPolicy).mockResolvedValue({
    ...socket,
    name: "Office desk",
    metadata: { ...socket.metadata, control_policy: "monitor_only" },
  });
  wrap(<DeviceSettingsPanel device={socket} />);

  await userEvent.clear(screen.getByRole("textbox", { name: "Device name" }));
  await userEvent.type(screen.getByRole("textbox", { name: "Device name" }), "Office desk");
  await userEvent.selectOptions(screen.getByRole("combobox", { name: "Control policy" }), "monitor_only");
  await userEvent.click(screen.getByRole("button", { name: "Save changes" }));

  await waitFor(() => expect(api.updateDevice).toHaveBeenCalledWith(socket.id, {
    name: "Office desk",
    room_id: socket.room_id,
  }));
  expect(api.updateDeviceControlPolicy).toHaveBeenCalledWith(socket.id, "monitor_only");
});

it("removes ordinary controls from monitor-only devices", () => {
  const monitored = {
    ...socket,
    metadata: { ...socket.metadata, control_policy: "monitor_only" as const },
  };
  wrap(<DeviceRow device={monitored} />);

  expect(screen.queryByRole("button", { name: /Turn off/ })).not.toBeInTheDocument();
  expect(screen.getByText("On")).toBeInTheDocument();
});

it("requires confirmation and the protected endpoint for protected control", async () => {
  const confirm = vi.spyOn(window, "confirm").mockReturnValue(true);
  const protectedDevice = {
    ...socket,
    metadata: { ...socket.metadata, control_policy: "protected" as const },
  };
  wrap(
    <DeviceCapabilityControl
      device={protectedDevice}
      capability={protectedDevice.capabilities[0]}
      protectedOverride
    />,
  );

  await userEvent.click(screen.getByRole("button", { name: "Turn off Office Socket 1 switch" }));
  expect(confirm).toHaveBeenCalledOnce();
  expect(api.protectedCommand).toHaveBeenCalledWith(
    protectedDevice.id,
    protectedDevice.capabilities[0].id,
    false,
  );
  expect(api.command).not.toHaveBeenCalled();
  confirm.mockRestore();
});
