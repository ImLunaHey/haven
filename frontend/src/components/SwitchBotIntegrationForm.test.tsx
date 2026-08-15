import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import SwitchBotIntegrationForm from "./SwitchBotIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));
afterEach(cleanup);

const renderForm = (configured = false) => render(
  <QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}>
    <SwitchBotIntegrationForm settings={{ enabled: false, token_configured: configured, secret_configured: configured, poll_seconds: 60, timeout_seconds: 15 }} onCancel={vi.fn()} onSaved={vi.fn()} />
  </QueryClientProvider>,
);

test("requires and saves both signing credentials", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm();
  await userEvent.click(screen.getByRole("checkbox", { name: "Connect a SwitchBot account" }));
  await userEvent.type(screen.getByLabelText("SwitchBot API token"), "private-token");
  expect(screen.getByRole("button", { name: "Save SwitchBot account" })).toBeDisabled();
  await userEvent.type(screen.getByLabelText("SwitchBot client secret"), "private-secret");
  await userEvent.click(screen.getByRole("button", { name: "Save SwitchBot account" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
    integration: "switchbot",
    enabled: true,
    token: "private-token",
    secret: "private-secret",
    poll_seconds: 60,
    timeout_seconds: 15,
  }));
});

test("removes stored credentials together", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm(true);
  await userEvent.click(screen.getByRole("checkbox", { name: "Remove stored SwitchBot credentials" }));
  await userEvent.click(screen.getByRole("button", { name: "Save SwitchBot account" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ token: "", secret: "" })));
});
