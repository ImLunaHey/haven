import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Device } from "../types";
import PrinterStatusPanel from "./PrinterStatusPanel";

const printer: Device = {
  id: "printer",
  room_id: "office",
  name: "Office printer",
  available: true,
  metadata: { protocol: "ipp", integration: "ipp", address: "ipp:printer", manufacturer: "Brother", model: "HL-L2350DW", last_seen: "2026-08-11T00:00:00Z", energy_role: null, helper: null },
  capabilities: [
    { id: "state", name: "Printer state", kind: "enumeration", writable: false, unit: null, value: "processing", state_class: null, options: ["idle", "processing", "stopped"], constraints: null },
    { id: "jobs", name: "Queued jobs", kind: "count", writable: false, unit: null, value: 2, state_class: "measurement", options: [], constraints: null },
    { id: "accepting", name: "Accepting jobs", kind: "generic_boolean", writable: false, unit: null, value: true, state_class: null, options: [], constraints: null },
    { id: "attention", name: "Needs attention", kind: "problem", writable: false, unit: null, value: false, state_class: null, options: [], constraints: null },
    { id: "uptime", name: "Printer uptime", kind: "uptime", writable: false, unit: "s", value: 10_800, state_class: "measurement", options: [], constraints: null },
    { id: "black", name: "Black toner level", kind: "count", writable: false, unit: "%", value: 76, state_class: "measurement", options: [], constraints: null },
  ],
};

it("renders operational printer state and supplies", () => {
  render(<PrinterStatusPanel device={printer} />);
  expect(screen.getByRole("region", { name: "Printer status" })).toHaveTextContent("processing");
  expect(screen.getByText("2 jobs")).toBeInTheDocument();
  expect(screen.getByText("Accepted")).toBeInTheDocument();
  expect(screen.getByText("3h")).toBeInTheDocument();
  expect(screen.getByText("76%")).toBeInTheDocument();
});
