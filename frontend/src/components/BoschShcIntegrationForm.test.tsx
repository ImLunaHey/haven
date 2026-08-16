import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import BoschShcIntegrationForm from "./BoschShcIntegrationForm";

vi.mock("../api", () => ({ api: {
  updateIntegrationSettings: vi.fn(),
  discoverBoschShcControllers: vi.fn(),
  pairBoschShcController: vi.fn(),
} }));
afterEach(cleanup);

const empty = { enabled: false, poll_seconds: 300, timeout_seconds: 15, long_poll_seconds: 30, controllers: [] };
const renderForm = () => render(
  <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } })}>
    <BoschShcIntegrationForm settings={empty} onCancel={vi.fn()} onSaved={vi.fn()} />
  </QueryClientProvider>,
);

test("discovers and pairs without returning the system password to settings", async () => {
  vi.mocked(api.discoverBoschShcControllers).mockResolvedValue([{ id: "bosch-home", name: "Bosch SHC", host: "192.168.1.40" }]);
  vi.mocked(api.pairBoschShcController).mockResolvedValue({ bosch_shc: { ...empty, enabled: true, controllers: [{ id: "bosch-home", name: "Bosch SHC", host: "192.168.1.40", paired: true }] } } as never);
  renderForm();
  await userEvent.click(screen.getByRole("button", { name: "Find controllers" }));
  await userEvent.click(await screen.findByRole("button", { name: "Pair Bosch SHC" }));
  await userEvent.type(screen.getByLabelText("Bosch system password"), "controller-secret");
  await userEvent.click(screen.getByRole("button", { name: "Pair controller" }));
  await waitFor(() => expect(api.pairBoschShcController).toHaveBeenCalledWith({
    id: "bosch-home", name: "Bosch SHC", host: "192.168.1.40", system_password: "controller-secret",
  }));
  expect(await screen.findByText("Paired")).toBeInTheDocument();
  expect(screen.queryByDisplayValue("controller-secret")).not.toBeInTheDocument();
});

test("saves only paired controller metadata", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <BoschShcIntegrationForm settings={{ ...empty, enabled: true, controllers: [{ id: "home", name: "Home", host: "192.168.1.40", paired: true }] }} onCancel={vi.fn()} onSaved={vi.fn()} />
    </QueryClientProvider>,
  );
  await userEvent.click(screen.getByRole("button", { name: "Save Bosch setup" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
    integration: "bosch_shc", enabled: true, controllers: [{ id: "home", name: "Home", host: "192.168.1.40" }],
  })));
});
