import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import NestIntegrationForm from "./NestIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn(), startNestAuthorization: vi.fn() } }));
afterEach(cleanup);

test("saves Device Access credentials before starting OAuth", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  vi.mocked(api.startNestAuthorization).mockResolvedValue({ authorization_url: "https://nestservices.google.com/connect" });
  const popup = { document: { title: "" }, location: { href: "" }, close: vi.fn() };
  vi.spyOn(window, "open").mockReturnValue(popup as unknown as Window);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}>
    <NestIntegrationForm settings={{ enabled: false, project_id: "", client_id: "", redirect_uri: "", subscription_name: "", client_secret_configured: false, account_connected: false, poll_seconds: 60, event_poll_seconds: 10, timeout_seconds: 20 }} onCancel={vi.fn()} onSaved={vi.fn()} />
  </QueryClientProvider>);
  await userEvent.type(screen.getByLabelText("Nest Device Access project ID"), "device-project");
  await userEvent.type(screen.getByLabelText("Nest OAuth client ID"), "client-id");
  await userEvent.type(screen.getByLabelText("Nest OAuth client secret"), "private-secret");
  await userEvent.type(screen.getByLabelText("Nest OAuth callback URL"), "https://haven.example/api/integrations/nest/oauth/callback");
  await userEvent.click(screen.getByRole("button", { name: "Connect with Google" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
    integration: "nest",
    enabled: false,
    project_id: "device-project",
    client_secret: "private-secret",
  })));
  await waitFor(() => expect(api.startNestAuthorization).toHaveBeenCalled());
  expect(popup.location.href).toBe("https://nestservices.google.com/connect");
});
