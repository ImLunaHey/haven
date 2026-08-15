import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import SmartThingsIntegrationForm from "./SmartThingsIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));
afterEach(cleanup);

const renderForm = (accessTokenConfigured = false) => render(
  <QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}>
    <SmartThingsIntegrationForm settings={{ enabled: false, access_token_configured: accessTokenConfigured, poll_seconds: 60, timeout_seconds: 20 }} onCancel={vi.fn()} onSaved={vi.fn()} />
  </QueryClientProvider>,
);

test("requires and saves a new account token when enabling", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm();
  await userEvent.click(screen.getByRole("checkbox", { name: "Connect a SmartThings account" }));
  expect(screen.getByRole("button", { name: "Save SmartThings account" })).toBeDisabled();
  await userEvent.type(screen.getByLabelText("SmartThings access token"), "private-token");
  await userEvent.click(screen.getByRole("button", { name: "Save SmartThings account" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
    integration: "smartthings",
    enabled: true,
    access_token: "private-token",
    poll_seconds: 60,
    timeout_seconds: 20,
  }));
});

test("can explicitly remove a stored account token", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm(true);
  await userEvent.click(screen.getByRole("checkbox", { name: "Remove stored SmartThings token" }));
  await userEvent.click(screen.getByRole("button", { name: "Save SmartThings account" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ access_token: "" })));
});
