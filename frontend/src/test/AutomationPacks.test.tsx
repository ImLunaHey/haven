import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import AutomationPacks from "../components/AutomationPacks";

vi.mock("../api", () => ({
  api: {
    automationPacks: vi.fn(),
    installAutomationPack: vi.fn(),
  },
}));

function renderPacks() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  return render(<QueryClientProvider client={client}><AutomationPacks /></QueryClientProvider>);
}

describe("AutomationPacks", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.automationPacks).mockReset().mockResolvedValue([
      { id: "bathroom_ventilation", name: "Bathroom ventilation", description: "Runs the fan from humidity.", state: "ready", automation_count: 2, missing_requirements: [] },
      { id: "leak_response", name: "Leak response", description: "Warns immediately.", state: "missing_requirements", automation_count: 0, missing_requirements: ["A leak sensor"] },
    ]);
    vi.mocked(api.installAutomationPack).mockReset().mockResolvedValue([]);
  });

  it("installs only a pack backed by available capabilities", async () => {
    renderPacks();
    expect(await screen.findByText("Bathroom ventilation")).toBeInTheDocument();
    expect(screen.getByText("Needs A leak sensor")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Install Leak response" })).toBeDisabled();
    await userEvent.click(screen.getByRole("button", { name: "Install Bathroom ventilation" }));
    await waitFor(() => expect(api.installAutomationPack).toHaveBeenCalledWith("bathroom_ventilation"));
  });
});
