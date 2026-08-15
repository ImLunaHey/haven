import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import TuyaCloudIntegrationForm from "./TuyaCloudIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));
afterEach(cleanup);

test("saves a complete linked Smart Life project without leaking defaults", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><TuyaCloudIntegrationForm id="smart_life" name="Smart Life" settings={{ enabled: false, region: "central_europe", access_id: "", access_secret_configured: false, user_id: "", poll_seconds: 60, timeout_seconds: 20 }} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("checkbox", { name: "Connect Smart Life" }));
  await userEvent.type(screen.getByLabelText("Smart Life access ID"), "access-id");
  await userEvent.type(screen.getByLabelText("Smart Life user ID"), "user-id");
  await userEvent.type(screen.getByLabelText("Smart Life access secret"), "private-secret");
  await userEvent.click(screen.getByRole("button", { name: "Save Smart Life account" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "smart_life", enabled: true, region: "central_europe", access_id: "access-id", access_secret: "private-secret", user_id: "user-id", poll_seconds: 60, timeout_seconds: 20 }));
});
