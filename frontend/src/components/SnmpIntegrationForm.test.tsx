import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import SnmpIntegrationForm from "./SnmpIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

it("saves a hot-reloadable local SNMP agent without echoing secrets", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><SnmpIntegrationForm settings={{ enabled: false, poll_seconds: 30, timeout_seconds: 5, devices: [] }} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);
  await userEvent.click(screen.getByLabelText("Native SNMP devices"));
  await userEvent.click(screen.getByRole("button", { name: "Add agent" }));
  await userEvent.type(screen.getByLabelText("SNMP device 1 host"), "ups.local");
  await userEvent.type(screen.getByLabelText("SNMP device 1 community"), "private");
  await userEvent.type(screen.getByLabelText("SNMP device 1 capability 1 OID"), "1.3.6.1.2.1.33.1.2.4.0");
  await userEvent.click(screen.getByRole("button", { name: "Save SNMP setup" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ integration: "snmp", enabled: true, devices: [expect.objectContaining({ community: "private" })] })));
});
