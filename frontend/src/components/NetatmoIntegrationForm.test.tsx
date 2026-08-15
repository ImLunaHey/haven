import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import NetatmoIntegrationForm from "./NetatmoIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn(), startNetatmoAuthorization: vi.fn() } }));
afterEach(cleanup);

test("saves least-privilege settings before starting Netatmo OAuth", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  vi.mocked(api.startNetatmoAuthorization).mockResolvedValue({ authorization_url: "https://api.netatmo.com/oauth2/authorize" });
  const popup = { location: { href: "" }, close: vi.fn() };
  vi.spyOn(window, "open").mockReturnValue(popup as unknown as Window);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}>
    <NetatmoIntegrationForm settings={{ enabled: false, client_id: "", redirect_uri: "", scopes: "read_station", webhook_url: "", client_secret_configured: false, account_connected: false, webhook_secret_configured: false, poll_seconds: 300, event_poll_seconds: 60, timeout_seconds: 20 }} onCancel={vi.fn()} onSaved={vi.fn()} />
  </QueryClientProvider>);
  await userEvent.type(screen.getByLabelText("Netatmo OAuth client ID"), "client-id");
  await userEvent.type(screen.getByLabelText("Netatmo OAuth client secret"), "private-secret");
  await userEvent.type(screen.getByLabelText("Netatmo OAuth callback URL"), "https://haven.example/api/integrations/netatmo/oauth/callback");
  await userEvent.click(screen.getByRole("button", { name: "Connect Netatmo" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
    integration: "netatmo",
    enabled: false,
    scopes: "read_station",
    client_secret: "private-secret",
  })));
  await waitFor(() => expect(api.startNetatmoAuthorization).toHaveBeenCalled());
  expect(popup.location.href).toBe("https://api.netatmo.com/oauth2/authorize");
});
