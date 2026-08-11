import { fireEvent, render, within } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import SnmpTrackerEditor from "./SnmpTrackerEditor";
import { newSnmpTracker } from "./snmpIntegrationDraft";

it("edits MAC-table presence targets and removes them", () => {
  const onChange = vi.fn();
  const onRemove = vi.fn();
  const view = render(<SnmpTrackerEditor tracker={newSnmpTracker(1)} deviceIndex={0} index={0} onChange={onChange} onRemove={onRemove} />);
  const query = within(view.container);
  fireEvent.change(query.getByLabelText("SNMP device 1 presence target 1 base OID"), { target: { value: "1.3.6.1.2.1.4.22.1.2" } });
  expect(onChange).toHaveBeenLastCalledWith(expect.objectContaining({ base_oid: "1.3.6.1.2.1.4.22.1.2" }));
  fireEvent.click(query.getByRole("button", { name: "Remove SNMP device 1 presence target 1" }));
  expect(onRemove).toHaveBeenCalledOnce();
});
