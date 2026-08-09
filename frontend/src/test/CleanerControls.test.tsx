import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import CleanerControls from "../components/CleanerControls";
import type { Capability, Device } from "../types";

vi.mock("../api", () => ({
  api: { command: vi.fn() },
}));

const capability = (
  id: string,
  kind: Capability["kind"],
  value: Capability["value"],
  writable: boolean,
  options: string[] = [],
): Capability => ({
  id,
  kind,
  name: kind,
  writable,
  unit: null,
  value,
  state_class: null,
  options,
});

const metadata = {
  protocol: "simulation",
  integration: "simulation",
  address: null,
  manufacturer: "Haven Labs",
  model: "Orbit",
  last_seen: null,
  energy_role: null,
};

function renderCleaner(device: Device, automationCount = 1) {
  const client = new QueryClient({ defaultOptions: { mutations: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <CleanerControls device={device} automationCount={automationCount} />
    </QueryClientProvider>,
  );
}

describe("CleanerControls", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.command).mockReset().mockResolvedValue(undefined);
  });

  it("sends vacuum commands, selected rooms, and cleaning power through the backend", async () => {
    const vacuum: Device = {
      id: "vacuum",
      room_id: "lounge",
      name: "Robot Cleaner",
      available: true,
      metadata,
      capabilities: [
        capability("state", "vacuum_state", "docked", false),
        capability("command", "vacuum_command", "start", true, ["start", "pause", "return_home"]),
        capability("areas", "vacuum_areas", ["Lounge"], true, ["Lounge", "Kitchen", "Bedroom"]),
        capability("fan", "vacuum_fan_speed", "balanced", true, ["quiet", "balanced", "max"]),
      ],
    };
    renderCleaner(vacuum);

    expect(screen.getByText("1 active routine")).toBeInTheDocument();
    expect(screen.getByText("docked")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Pause" }));
    await waitFor(() => expect(api.command).toHaveBeenCalledWith("vacuum", "command", "pause"));

    await userEvent.click(screen.getByRole("button", { name: "Kitchen" }));
    await userEvent.click(screen.getByRole("button", { name: "Clean 2 rooms" }));
    await waitFor(() => expect(api.command).toHaveBeenCalledWith("vacuum", "areas", ["Lounge", "Kitchen"]));

    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Robot Cleaner cleaning power" }), "max");
    await waitFor(() => expect(api.command).toHaveBeenCalledWith("vacuum", "fan", "max"));
  });

  it("exposes only the mower actions reported by the device", async () => {
    const mower: Device = {
      id: "mower",
      room_id: "outside",
      name: "Robot Mower",
      available: true,
      metadata,
      capabilities: [
        capability("state", "lawn_mower_state", "paused", false),
        capability("command", "lawn_mower_command", "start_mowing", true, ["start_mowing", "dock"]),
      ],
    };
    renderCleaner(mower, 0);

    expect(screen.queryByRole("button", { name: "Pause" })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Dock" }));
    await waitFor(() => expect(api.command).toHaveBeenCalledWith("mower", "command", "dock"));
  });
});
