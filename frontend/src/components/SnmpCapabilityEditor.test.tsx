import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import SnmpCapabilityEditor from "./SnmpCapabilityEditor";
import { newSnmpCapability } from "./snmpIntegrationDraft";

it("edits typed mappings and enables a SET command", async () => {
  const onChange = vi.fn();
  const { rerender } = render(<SnmpCapabilityEditor capability={newSnmpCapability()} deviceIndex={0} index={0} onChange={onChange} onRemove={vi.fn()} />);
  await userEvent.selectOptions(screen.getByLabelText("SNMP device 1 capability 1 value type"), "boolean");
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({ value_type: "boolean" }));

  const boolean = { ...newSnmpCapability(), value_type: "boolean" as const, true_value: "1", false_value: "2" };
  rerender(<SnmpCapabilityEditor capability={boolean} deviceIndex={0} index={0} onChange={onChange} onRemove={vi.fn()} />);
  await userEvent.click(screen.getByLabelText("SNMP device 1 capability 1 writable"));
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({ command: expect.objectContaining({ value_type: "integer", true_value: "1", false_value: "2" }) }));
  rerender(<SnmpCapabilityEditor capability={{ ...boolean, command: { oid: null, value_type: "integer", true_value: "1", false_value: "2" } }} deviceIndex={0} index={0} onChange={onChange} onRemove={vi.fn()} />);
  await userEvent.selectOptions(screen.getAllByLabelText("SNMP device 1 capability 1 write type").at(-1)!, "counter64");
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({ command: expect.objectContaining({ value_type: "counter64" }) }));
});

it("accepts every domain capability kind and text value options", async () => {
  const onChange = vi.fn();
  const view = render(<SnmpCapabilityEditor capability={newSnmpCapability()} deviceIndex={0} index={0} onChange={onChange} onRemove={vi.fn()} />);
  const query = within(view.container);
  fireEvent.change(query.getByLabelText("SNMP device 1 capability 1 kind"), { target: { value: "signal_strength" } });
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({ kind: "signal_strength" }));

  view.rerender(<SnmpCapabilityEditor capability={{ ...newSnmpCapability(), value_type: "text" }} deviceIndex={0} index={0} onChange={onChange} onRemove={vi.fn()} />);
  fireEvent.change(query.getByLabelText("SNMP device 1 capability 1 options"), { target: { value: "online, standby, fault" } });
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({ options: ["online", "standby", "fault"] }));
});
