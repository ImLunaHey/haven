import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import HomeKitCommissioningPanel from "../components/HomeKitCommissioningPanel";
import type { HomeKitControllerStatus } from "../types";

vi.mock("../api", () => ({ api: { homeKitController: vi.fn(), discoverHomeKit: vi.fn(), pairHomeKit: vi.fn() } }));

const ready: HomeKitControllerStatus = { enabled: true, state: "ready", paired_accessories: [], discovered: [], detail: "Ready." };
const found: HomeKitControllerStatus = { ...ready, discovered: [{ id: "AA:BB", name: "Desk Lamp", paired: false, category: 5, transport: "ip" }] };

function renderPanel() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  return render(<QueryClientProvider client={client}><HomeKitCommissioningPanel /></QueryClientProvider>);
}

describe("HomeKitCommissioningPanel", () => {
  afterEach(cleanup);
  beforeEach(() => {
    vi.mocked(api.homeKitController).mockReset().mockResolvedValue(ready);
    vi.mocked(api.discoverHomeKit).mockReset().mockResolvedValue(found);
    vi.mocked(api.pairHomeKit).mockReset().mockResolvedValue({ ...found, paired_accessories: ["AA:BB"] });
  });

  it("discovers and securely pairs a direct accessory", async () => {
    renderPanel();
    await userEvent.click(await screen.findByRole("button", { name: "Scan" }));
    expect(await screen.findByText("Desk Lamp")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Pair" }));
    await userEvent.type(screen.getByLabelText("HomeKit setup code"), "123-45-678");
    await userEvent.click(screen.getByRole("button", { name: "Pair securely" }));
    await waitFor(() => expect(api.pairHomeKit).toHaveBeenCalledWith({ accessory_id: "AA:BB", setup_code: "123-45-678" }));
  });
});
