import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import YaleXsIntegrationForm from "./YaleXsIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn(), startYaleXsAuthorization: vi.fn() } }));
afterEach(cleanup);

test("saves Yale credentials before starting OAuth", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  vi.mocked(api.startYaleXsAuthorization).mockResolvedValue({ authorization_url: "https://oauth.aaecosystem.com/authorize" });
  const popup = { location: { href: "" }, close: vi.fn() };
  vi.spyOn(window, "open").mockReturnValue(popup as unknown as Window);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}>
    <YaleXsIntegrationForm brand="yale" name="Yale Home" settings={{ enabled: false, client_id: "", redirect_uri: "", client_secret_configured: false, account_connected: false, poll_seconds: 30, timeout_seconds: 20 }} onCancel={vi.fn()} onSaved={vi.fn()} />
  </QueryClientProvider>);
  await userEvent.type(screen.getByLabelText("Yale Home OAuth client ID"), "client-id");
  await userEvent.type(screen.getByLabelText("Yale Home OAuth client secret"), "private-secret");
  await userEvent.type(screen.getByLabelText("Yale Home OAuth callback URL"), "https://haven.example/api/integrations/yale/oauth/callback");
  await userEvent.click(screen.getByRole("button", { name: "Connect Yale Home" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
    integration: "yale",
    enabled: false,
    client_secret: "private-secret",
  })));
  await waitFor(() => expect(api.startYaleXsAuthorization).toHaveBeenCalledWith("yale"));
  expect(popup.location.href).toBe("https://oauth.aaecosystem.com/authorize");
});
