import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import GoogleCastIntegrationForm from "./GoogleCastIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

describe("GoogleCastIntegrationForm", () => {
  afterEach(cleanup);

  it("saves automatic local discovery through the shared settings mutation", async () => {
    vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
    const client = new QueryClient({ defaultOptions: { mutations: { retry: false } } });
    render(<QueryClientProvider client={client}><GoogleCastIntegrationForm settings={{ enabled: false, scan_seconds: 30, search_seconds: 3 }} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);
    await userEvent.click(screen.getByRole("checkbox", { name: "Native Google Cast" }));
    await userEvent.clear(screen.getByLabelText("Google Cast rescan interval"));
    await userEvent.type(screen.getByLabelText("Google Cast rescan interval"), "60");
    await userEvent.click(screen.getByRole("button", { name: "Save Google Cast setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "google_cast", enabled: true, scan_seconds: 60, search_seconds: 3 }));
  });
});
