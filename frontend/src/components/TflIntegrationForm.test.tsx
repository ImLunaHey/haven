import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import { TFL_MODES } from "../tflModes";
import TflIntegrationForm from "./TflIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

it("configures TfL by transport mode instead of raw line identifiers", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  const onSaved = vi.fn();
  const allLines = TFL_MODES.flatMap((mode) => mode.lineIds);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><TflIntegrationForm settings={{ enabled: true, app_key_configured: false, line_ids: [...allLines], poll_seconds: 30 }} onCancel={vi.fn()} onSaved={onSaved} /></QueryClientProvider>);

  expect(screen.getByRole("checkbox", { name: "Enable Tube" })).toBeChecked();
  expect(screen.getByRole("checkbox", { name: "Enable Overground" })).toBeChecked();
  await userEvent.click(screen.getByRole("checkbox", { name: "Enable Overground" }));
  await userEvent.click(screen.getByRole("button", { name: "Save TfL" }));

  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
    integration: "tfl",
    enabled: true,
    line_ids: expect.not.arrayContaining(["liberty", "lioness", "mildmay", "suffragette", "weaver", "windrush"]),
  })));
  await waitFor(() => expect(onSaved).toHaveBeenCalled());
});
