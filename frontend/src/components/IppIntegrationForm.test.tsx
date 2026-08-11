import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import IppIntegrationForm from "./IppIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

it("saves hot-reloadable native printer discovery settings", async () => {
  const onSaved = vi.fn();
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><IppIntegrationForm settings={{ enabled: false, discovery_seconds: 300, search_seconds: 4, timeout_seconds: 8, verify_tls: false }} onCancel={vi.fn()} onSaved={onSaved} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("checkbox", { name: "Automatic printer discovery" }));
  await userEvent.click(screen.getByRole("checkbox", { name: "Require trusted IPPS certificates" }));
  await userEvent.click(screen.getByRole("button", { name: "Save printer setup" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "ipp", enabled: true, discovery_seconds: 300, search_seconds: 4, timeout_seconds: 8, verify_tls: true }));
  expect(onSaved).toHaveBeenCalledOnce();
});
