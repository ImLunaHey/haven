import "../test/componentTestHarness";
import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { api } from "../api";
import { cap, data, metadata, wrap } from "../test/componentTestHarness";
import type { Capability, Device } from "../types";
import RuntimeHealthPanel from "./RuntimeHealthPanel";

function reading(id: string, kind: Capability["kind"], name: string, value: number, unit: string) {
  return { ...cap(id, kind, value, unit), name, state_class: "measurement" as const };
}

const systemMonitor: Device = {
  id: "system-monitor",
  room_id: null,
  name: "Haven host",
  available: true,
  metadata: { ...metadata, integration: "system_monitor" },
  capabilities: [
    reading("host-cpu", "cpu_usage", "CPU Usage", 35.2, "%"),
    reading("host-memory", "memory_usage", "Memory Usage", 50, "%"),
    reading("host-disk", "disk_usage", "Disk Usage", 61, "%"),
    reading("host-load", "load_average", "Load Average", 1.25, "load"),
    reading("host-uptime", "uptime", "Uptime", 90_000, "s"),
    reading("host-memory-used", "data_size", "Host memory used", 8_192, "MiB"),
    reading("host-memory-total", "data_size", "Host memory total", 16_384, "MiB"),
    reading("process-cpu", "cpu_usage", "Haven process CPU usage", 2.5, "%"),
    reading("process-memory", "memory_usage", "Haven process memory usage", 1.6, "%"),
    reading("process-rss", "data_size", "Haven resident memory", 256.4, "MiB"),
    reading("process-uptime", "uptime", "Haven process uptime", 7_200, "s"),
  ],
};

describe("RuntimeHealthPanel", () => {
  it("separates host-wide and Haven process resource use", () => {
    wrap(<RuntimeHealthPanel connected data={{ ...data, home: { ...data.home, services: [systemMonitor] } }} health={{ status: "ok", database: "connected", uptime_seconds: 7_200, integrations: {} }} />);

    expect(screen.getByRole("button", { name: "Open Host CPU history: 35.2%" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open Host Memory history: 50.0%" })).toHaveTextContent("8.0 GiB of 16.0 GiB");
    expect(screen.getByRole("button", { name: "Open Haven process CPU history: 2.5%" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open Haven process Resident memory history: 256.4 MiB" })).toHaveTextContent("1.6% of host RAM");
    expect(screen.getByText("Resources used by this Haven process, separate from the rest of the host.")).toBeInTheDocument();
  });

  it("opens local history and changes the selected range", async () => {
    wrap(<RuntimeHealthPanel connected data={{ ...data, home: { ...data.home, services: [systemMonitor] } }} health={{ status: "ok", database: "connected", uptime_seconds: 7_200, integrations: {} }} />);

    await userEvent.click(screen.getByRole("button", { name: "Open Haven process Resident memory history: 256.4 MiB" }));
    const dialog = screen.getByRole("dialog", { name: "Haven resident memory history" });
    expect(within(dialog).getByRole("heading", { name: "Haven resident memory" })).toBeInTheDocument();
    await waitFor(() => expect(api.history).toHaveBeenCalledWith("process-rss", "24h"));

    await userEvent.click(within(dialog).getByRole("button", { name: "7 days" }));
    await waitFor(() => expect(api.history).toHaveBeenCalledWith("process-rss", "7d"));
    await userEvent.click(within(dialog).getByRole("button", { name: "Close" }));
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("keeps unavailable readings non-interactive", () => {
    wrap(<RuntimeHealthPanel connected data={data} health={{ status: "ok", database: "connected", uptime_seconds: 60, integrations: {} }} />);

    expect(screen.getByText("Enable System Monitor in the local configuration to collect CPU, memory, disk, load, and host uptime.")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Open Host CPU history/ })).not.toBeInTheDocument();
    expect(screen.getByText("1m")).toBeInTheDocument();
  });
});
