import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import LifxIntegrationForm from "./LifxIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn().mockResolvedValue({}) } }));

it("saves a hot-reloadable relay channel override", async () => {
  const onSaved = vi.fn();
  const settings = { enabled: true, discovery_enabled: false, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3, transition_ms: 300, devices: [{ id: "wall-switch", name: "Wall switch", host: "10.0.0.61", port: 56_700, target: "d0:73:d5:12:34:56", relay_count: null }] };
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><LifxIntegrationForm settings={settings} onCancel={vi.fn()} onSaved={onSaved} /></QueryClientProvider>);
  await userEvent.type(screen.getByRole("spinbutton", { name: "LIFX device 1 relay count" }), "4");
  await userEvent.click(screen.getByRole("button", { name: "Save LIFX setup" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ integration: "lifx", devices: [expect.objectContaining({ id: "wall-switch", relay_count: 4 })] })));
  expect(onSaved).toHaveBeenCalledOnce();
});
