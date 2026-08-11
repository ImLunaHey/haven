import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { Capability } from "../types";
import CapabilityHistoryChart from "./CapabilityHistoryChart";
import CapabilityHistoryMessage from "./CapabilityHistoryMessage";
import CapabilityHistoryStatistic from "./CapabilityHistoryStatistic";
import { formatCapabilityHistoryValue } from "./capabilityHistoryFormat";

vi.mock("../api", () => ({
  api: {
    history: vi.fn(),
  },
}));

const power: Capability = {
  id: "power",
  kind: "power",
  name: "Power",
  writable: false,
  unit: "W",
  value: 74.951,
  state_class: "measurement",
  options: [],
  constraints: null,
};

function renderChart() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <CapabilityHistoryChart capability={power} />
    </QueryClientProvider>,
  );
}

describe("CapabilityHistoryChart", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.history).mockReset().mockResolvedValue([
      { capability_id: "power", timestamp: "2026-08-11T15:20:00Z", value: 0 },
      { capability_id: "power", timestamp: "2026-08-11T15:40:00Z", value: 68.4 },
      { capability_id: "power", timestamp: "2026-08-11T15:50:00Z", value: 74.951 },
    ]);
  });

  it("labels both axes and presents useful live statistics", async () => {
    renderChart();

    const chart = await screen.findByRole("img", { name: "Power history chart for the last 24 hours" });
    expect(chart).toHaveClass("overflow-hidden", "max-w-full", "min-w-0");
    expect(screen.getByText("Vertical axis: Power (W)")).toBeInTheDocument();
    expect(screen.getByText("Horizontal axis: Time")).toBeInTheDocument();
    expect(screen.getByText("Power trend")).toBeInTheDocument();
    expect(screen.getByText("3 local readings")).toBeInTheDocument();
    expect(screen.getByText("24 hour history")).toBeInTheDocument();
    expect(screen.getAllByText("74.95W")).toHaveLength(2);
    expect(screen.getByText("0W")).toBeInTheDocument();
  });

  it("shows a quiet collection state before telemetry exists", async () => {
    vi.mocked(api.history).mockResolvedValue([]);
    renderChart();
    expect(await screen.findByText("Collecting the first readings for this device.")).toBeInTheDocument();
  });
});

describe("capability history supporting components", () => {
  afterEach(cleanup);

  it("formats statistics with their capability unit", () => {
    render(<dl><CapabilityHistoryStatistic label="Maximum" value={74.951} unit="W" /></dl>);
    expect(screen.getByText("Maximum")).toBeInTheDocument();
    expect(screen.getByText("74.95W")).toBeInTheDocument();
    expect(formatCapabilityHistoryValue(0.005, "kWh")).toBe("0.005kWh");
  });

  it("renders chart states without creating another chart component", () => {
    render(<CapabilityHistoryMessage message="Collecting readings." />);
    expect(screen.getByText("Collecting readings.")).toBeInTheDocument();
  });
});
