import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import RokuIntegrationForm from "./RokuIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

it("saves hot-reloadable native Roku discovery settings", async () => {
  const onSaved = vi.fn();
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><RokuIntegrationForm settings={{ enabled: false, scan_seconds: 30, search_seconds: 3, timeout_seconds: 5 }} onCancel={vi.fn()} onSaved={onSaved} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("checkbox", { name: "Automatic Roku discovery" }));
  await userEvent.click(screen.getByRole("button", { name: "Save Roku setup" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "roku", enabled: true, scan_seconds: 30, search_seconds: 3, timeout_seconds: 5 }));
  expect(onSaved).toHaveBeenCalledOnce();
});
