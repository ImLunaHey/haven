import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { api } from "../api";
import UsgsEarthquakesIntegrationForm from "./UsgsEarthquakesIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

test("enables the native USGS feed with its bounded interval", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  const onSaved = vi.fn();
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><UsgsEarthquakesIntegrationForm settings={{ enabled: false, poll_seconds: 60 }} onCancel={vi.fn()} onSaved={onSaved} /></QueryClientProvider>);

  await userEvent.click(screen.getByRole("checkbox", { name: "Monitor earthquakes" }));
  await userEvent.clear(screen.getByRole("spinbutton", { name: "Earthquake update interval" }));
  await userEvent.type(screen.getByRole("spinbutton", { name: "Earthquake update interval" }), "300");
  await userEvent.click(screen.getByRole("button", { name: "Save earthquake monitoring" }));

  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "usgs_earthquakes", enabled: true, poll_seconds: 300 }));
  await waitFor(() => expect(onSaved).toHaveBeenCalled());
});
