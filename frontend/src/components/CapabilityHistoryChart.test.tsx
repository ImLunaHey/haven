import { useState, useTransition } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { Capability, HistoryPoint } from "../types";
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

const powerHistory: HistoryPoint[] = [
  { capability_id: "power", timestamp: "2026-08-11T15:20:00Z", value: 0, recording_state: "recorded", missing_reason: null, recovered_change: null },
  { capability_id: "power", timestamp: "2026-08-11T15:40:00Z", value: 68.4, recording_state: "recorded", missing_reason: null, recovered_change: null },
  { capability_id: "power", timestamp: "2026-08-11T15:50:00Z", value: 74.951, recording_state: "recorded", missing_reason: null, recovered_change: null },
];

function renderChart() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <CapabilityHistoryChart capability={power} />
    </QueryClientProvider>,
  );
}

function TransitioningChart() {
  const [range, setRange] = useState("24h");
  const [isPending, startTransition] = useTransition();
  return (
    <>
      <button onClick={() => startTransition(() => setRange("7d"))} type="button">7 days</button>
      <span aria-busy={isPending} role="status">{isPending ? "Updating history…" : ""}</span>
      <CapabilityHistoryChart capability={power} range={range} />
    </>
  );
}

describe("CapabilityHistoryChart", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.history).mockReset().mockResolvedValue(powerHistory);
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

  it("updates range data without replacing the mounted chart host", async () => {
    let resolveSevenDays!: (points: Awaited<ReturnType<typeof api.history>>) => void;
    vi.mocked(api.history).mockImplementation((_capabilityId, range) =>
      range === "7d"
        ? new Promise((resolve) => {
            resolveSevenDays = resolve;
          })
        : Promise.resolve(powerHistory),
    );
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      <QueryClientProvider client={client}>
        <TransitioningChart />
      </QueryClientProvider>,
    );

    const initialChart = await screen.findByRole("img", {
      name: "Power history chart for the last 24 hours",
    });
    const chartHost = initialChart.closest(".ts-chart-host");
    await userEvent.click(screen.getByRole("button", { name: "7 days" }));

    expect(screen.getByRole("status")).toHaveAttribute("aria-busy", "true");
    expect(screen.getByRole("status")).toHaveTextContent("Updating history…");
    expect(screen.getByRole("img", { name: "Power history chart for the last 24 hours" }).closest(".ts-chart-host")).toBe(chartHost);

    await act(async () => {
      resolveSevenDays(powerHistory.map((point) => ({ ...point, timestamp: "2026-08-08T15:20:00Z" })));
    });

    const updatedChart = await screen.findByRole("img", {
      name: "Power history chart for the last 7 days",
    });
    expect(updatedChart.closest(".ts-chart-host")).toBe(chartHost);
    await waitFor(() => expect(screen.getByRole("status")).toHaveAttribute("aria-busy", "false"));
  });

  it("contains a failed history request and retries it locally", async () => {
    const consoleError = vi.spyOn(console, "error").mockImplementation(() => undefined);
    vi.mocked(api.history).mockRejectedValueOnce(new Error("offline"));
    renderChart();

    expect(await screen.findByRole("alert")).toHaveTextContent("History will return when the backend reconnects.");
    vi.mocked(api.history).mockResolvedValue(powerHistory);
    await userEvent.click(screen.getByRole("button", { name: "Try again" }));

    expect(await screen.findByRole("img", { name: "Power history chart for the last 24 hours" })).toBeInTheDocument();
    consoleError.mockRestore();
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
