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
      { capability_id: "power", timestamp: "2026-08-11T15:20:00Z", value: 0, recording_state: "recorded", missing_reason: null, recovered_change: null },
      { capability_id: "power", timestamp: "2026-08-11T15:40:00Z", value: 68.4, recording_state: "recorded", missing_reason: null, recovered_change: null },
      { capability_id: "power", timestamp: "2026-08-11T15:50:00Z", value: 74.951, recording_state: "recorded", missing_reason: null, recovered_change: null },
    ]);
  });

  it("labels both axes and presents useful live statistics", async () => {
    renderChart();

    const chart = await screen.findByRole("img", { name: "Power history chart for the last 24 hours" });
    expect(chart.closest(".overflow-hidden")).toHaveClass("overflow-hidden", "max-w-full", "min-w-0");
    expect(Number(chart.querySelector('[data-ts-key^="y-tick-label:"]')?.getAttribute("x"))).toBeGreaterThan(0);
    expect(Number(chart.querySelector('[data-ts-key="x-label"]')?.getAttribute("y"))).toBeLessThanOrEqual(280);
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

  it("uses only recorded values for statistics and labels missing reasons", async () => {
    vi.mocked(api.history).mockResolvedValue([
      { capability_id: "power", timestamp: "2026-08-11T15:20:00Z", value: 0, recording_state: "recorded", missing_reason: null, recovered_change: null },
      { capability_id: "power", timestamp: "2026-08-11T15:30:00Z", value: null, recording_state: "missing", missing_reason: "device_unavailable", recovered_change: null },
      { capability_id: "power", timestamp: "2026-08-11T15:40:00Z", value: 100, recording_state: "estimated", missing_reason: null, recovered_change: null },
      { capability_id: "power", timestamp: "2026-08-11T15:50:00Z", value: 10, recording_state: "recorded", missing_reason: null, recovered_change: null },
    ]);

    renderChart();

    expect(await screen.findByText("2 local readings")).toBeInTheDocument();
    expect(screen.getByText("5W")).toBeInTheDocument();
    expect(screen.getByLabelText("Recording continuity")).toHaveTextContent("Device was unavailable");
  });

  it("describes reconstructed cumulative change without drawing an instantaneous value", async () => {
    vi.mocked(api.history).mockResolvedValue([
      { capability_id: "power", timestamp: "2026-08-11T15:20:00Z", value: 10, recording_state: "recorded", missing_reason: null, recovered_change: null },
      { capability_id: "power", timestamp: "2026-08-11T15:30:00Z", value: null, recording_state: "reconstructed", missing_reason: "haven_offline", recovered_change: 0.6 },
      { capability_id: "power", timestamp: "2026-08-11T15:40:00Z", value: 10.6, recording_state: "recorded", missing_reason: null, recovered_change: null },
    ]);

    renderChart();

    const continuity = await screen.findByLabelText("Recording continuity");
    expect(continuity).toHaveTextContent("Haven was offline");
    expect(continuity).toHaveTextContent("exact cumulative change recovered");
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
