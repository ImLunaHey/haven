import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import FloIntegrationForm from "./FloIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));
afterEach(cleanup);
const renderForm = (configured = false) => render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><FloIntegrationForm settings={{ enabled: false, username: "", password_configured: configured, poll_seconds: 60, timeout_seconds: 20 }} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);

test("requires account credentials and saves them", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm();
  await userEvent.click(screen.getByRole("checkbox", { name: "Connect a Flo account" }));
  await userEvent.type(screen.getByLabelText("Flo account email"), "owner@example.com");
  await userEvent.type(screen.getByLabelText("Flo account password"), "private");
  await userEvent.click(screen.getByRole("button", { name: "Save Flo account" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "flo", enabled: true, username: "owner@example.com", password: "private", poll_seconds: 60, timeout_seconds: 20 }));
});

test("can remove a stored password while disabled", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm(true);
  await userEvent.click(screen.getByRole("checkbox", { name: "Remove stored Flo password" }));
  await userEvent.click(screen.getByRole("button", { name: "Save Flo account" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ password: "" })));
});
