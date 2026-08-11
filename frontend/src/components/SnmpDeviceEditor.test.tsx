import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import SnmpDeviceEditor from "./SnmpDeviceEditor";
import { newSnmpDevice } from "./snmpIntegrationDraft";

it("reveals SNMPv3 security fields and adds capability mappings", async () => {
  const onChange = vi.fn();
  const device = newSnmpDevice(1);
  const { rerender } = render(<SnmpDeviceEditor device={device} index={0} onChange={onChange} onRemove={vi.fn()} />);
  await userEvent.selectOptions(screen.getByLabelText("SNMP device 1 version"), "v3");
  const v3 = onChange.mock.calls.at(-1)?.[0];
  expect(v3.version).toBe("v3");
  rerender(<SnmpDeviceEditor device={v3} index={0} onChange={onChange} onRemove={vi.fn()} />);
  expect(screen.getByLabelText("SNMP device 1 username")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Add capability" }));
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({ capabilities: expect.arrayContaining([expect.anything(), expect.anything()]) }));
  await userEvent.click(screen.getByRole("button", { name: "Add target" }));
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({ trackers: [expect.objectContaining({ id: "presence-1" })] }));
});

it("clears incompatible secrets when the security level changes", async () => {
  const onChange = vi.fn();
  const device = {
    ...newSnmpDevice(1),
    version: "v3" as const,
    username: "haven",
    auth_protocol: "sha256" as const,
    auth_password: "authentication",
    auth_password_configured: true,
    privacy_protocol: "aes128" as const,
    privacy_password: "encryption",
    privacy_password_configured: true,
  };
  const view = render(<SnmpDeviceEditor device={device} index={0} onChange={onChange} onRemove={vi.fn()} />);
  const query = within(view.container);

  await userEvent.selectOptions(query.getByLabelText("SNMP device 1 authentication protocol"), "");
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({
    auth_protocol: null,
    auth_password: "",
    privacy_protocol: null,
    privacy_password: "",
  }));

  view.rerender(<SnmpDeviceEditor device={device} index={0} onChange={onChange} onRemove={vi.fn()} />);
  await userEvent.selectOptions(query.getByLabelText("SNMP device 1 version"), "v2c");
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({
    version: "v2c",
    username: "",
    auth_protocol: null,
    auth_password: "",
    privacy_protocol: null,
    privacy_password: "",
  }));
});
