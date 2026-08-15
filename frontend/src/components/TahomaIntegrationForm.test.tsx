import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import TahomaIntegrationForm from "./TahomaIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));
afterEach(cleanup);

const renderForm = (configured = false) => render(
  <QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}>
    <TahomaIntegrationForm settings={{ enabled: false, host: "", token_configured: configured, verify_tls: false, poll_seconds: 60, timeout_seconds: 10 }} onCancel={vi.fn()} onSaved={vi.fn()} />
  </QueryClientProvider>,
);

test("requires a local HTTPS origin and saves a developer token", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm();
  await userEvent.click(screen.getByRole("checkbox", { name: "Connect a TaHoma gateway" }));
  await userEvent.type(screen.getByLabelText("TaHoma gateway origin"), "https://gateway-1234.local:8443");
  await userEvent.type(screen.getByLabelText("TaHoma developer token"), "private-token");
  await userEvent.click(screen.getByRole("button", { name: "Save TaHoma gateway" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
    integration: "tahoma", enabled: true, host: "https://gateway-1234.local:8443", token: "private-token", verify_tls: false, poll_seconds: 60, timeout_seconds: 10,
  }));
});

test("can explicitly remove a stored token while disabled", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm(true);
  await userEvent.click(screen.getByRole("checkbox", { name: "Remove stored TaHoma token" }));
  await userEvent.click(screen.getByRole("button", { name: "Save TaHoma gateway" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ token: "" })));
});
