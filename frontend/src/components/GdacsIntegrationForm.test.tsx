import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { api } from "../api";
import GdacsIntegrationForm from "./GdacsIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

test("enables native GDACS alerts with a provider severity threshold", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  const onSaved = vi.fn();
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><GdacsIntegrationForm settings={{ enabled: false, poll_seconds: 360, minimum_alert_level: "orange" }} onCancel={vi.fn()} onSaved={onSaved} /></QueryClientProvider>);

  await userEvent.click(screen.getByRole("checkbox", { name: "Monitor global disaster alerts" }));
  await userEvent.selectOptions(screen.getByRole("combobox", { name: "Minimum disaster alert level" }), "red");
  await userEvent.clear(screen.getByRole("spinbutton", { name: "Disaster alert update interval" }));
  await userEvent.type(screen.getByRole("spinbutton", { name: "Disaster alert update interval" }), "600");
  await userEvent.click(screen.getByRole("button", { name: "Save disaster monitoring" }));

  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "gdacs", enabled: true, poll_seconds: 600, minimum_alert_level: "red" }));
  await waitFor(() => expect(onSaved).toHaveBeenCalled());
});
