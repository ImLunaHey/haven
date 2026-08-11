import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import RpiPowerIntegrationForm from "./RpiPowerIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

it("saves hot-reloadable Raspberry Pi power settings", async () => {
  const onSaved = vi.fn();
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><RpiPowerIntegrationForm settings={{ enabled: false, poll_seconds: 30 }} onCancel={vi.fn()} onSaved={onSaved} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("checkbox", { name: "Monitor this Raspberry Pi" }));
  await userEvent.clear(screen.getByRole("spinbutton", { name: "Power check interval" }));
  await userEvent.type(screen.getByRole("spinbutton", { name: "Power check interval" }), "60");
  await userEvent.click(screen.getByRole("button", { name: "Save power monitoring" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "rpi_power", enabled: true, poll_seconds: 60 }));
  expect(onSaved).toHaveBeenCalledOnce();
});
