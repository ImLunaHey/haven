import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import ThreadIntegrationForm from "./ThreadIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

describe("ThreadIntegrationForm", () => {
  afterEach(cleanup);

  it("saves every hot-reloadable discovery setting", async () => {
    vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
    const client = new QueryClient({ defaultOptions: { mutations: { retry: false } } });
    render(<QueryClientProvider client={client}><ThreadIntegrationForm onCancel={vi.fn()} onSaved={vi.fn()} settings={{ enabled: true, scan_seconds: 60, search_seconds: 5 }} /></QueryClientProvider>);

    await userEvent.clear(screen.getByLabelText("Thread scan interval"));
    await userEvent.type(screen.getByLabelText("Thread scan interval"), "120");
    await userEvent.clear(screen.getByLabelText("Thread search window"));
    await userEvent.type(screen.getByLabelText("Thread search window"), "8");
    await userEvent.click(screen.getByRole("button", { name: "Save Thread setup" }));

    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "thread", enabled: true, scan_seconds: 120, search_seconds: 8 }));
  });
});
