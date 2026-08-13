import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import EnergyBreakdownList from "./EnergyBreakdownList";

describe("EnergyBreakdownList", () => {
  it("renders measured usage and an accessible share bar", () => {
    render(<EnergyBreakdownList title="Usage by device" emptyMessage="Empty" items={[{
      id: "rack", name: "Network Rack", power_w: 72, measured_power_w: 72, estimated_power_w: 0, energy_today_kwh: 1.2, share_percent: 35.3, home_contribution_w: 72, parent_device_id: null, parent_device_name: null, downstream_unmetered_w: 0, metering_warning: null,
    }]} />);
    expect(screen.getByText("Network Rack")).toBeInTheDocument();
    expect(screen.getByText("72 W")).toBeInTheDocument();
    expect(screen.getByLabelText("Network Rack 35.3 percent")).toBeInTheDocument();
  });

  it("labels inferred consumption separately from measured power", () => {
    render(<EnergyBreakdownList title="Usage by device" emptyMessage="Empty" items={[{
      id: "lamp", name: "Floor Lamp", power_w: 4.7, measured_power_w: 0, estimated_power_w: 4.7, energy_today_kwh: null, share_percent: 2.3, home_contribution_w: 4.7, parent_device_id: null, parent_device_name: null, downstream_unmetered_w: 0, metering_warning: null,
    }]} />);
    expect(screen.getByText("Estimated")).toBeInTheDocument();
    expect(screen.getByText("Live + estimates")).toBeInTheDocument();
  });

  it("shows a downstream meter as an included contribution", async () => {
    render(<EnergyBreakdownList title="Usage by device" emptyMessage="Empty" items={[{
      id: "monitor", name: "Desk Monitor", power_w: 40, measured_power_w: 40, estimated_power_w: 0, energy_today_kwh: null, share_percent: 40, home_contribution_w: 40, parent_device_id: "board", parent_device_name: "Office Power Board", downstream_unmetered_w: 0, metering_warning: null,
    }]} />);
    expect(screen.getByText("Included in Office Power Board")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Show details for Desk Monitor" }));
    expect(screen.getByText("Home contribution")).toBeInTheDocument();
    expect(screen.getByText("Fed by")).toBeInTheDocument();
  });

  it("explains when no meters are available", () => {
    render(<EnergyBreakdownList title="Usage by room" emptyMessage="Assign a meter" items={[]} />);
    expect(screen.getByText("Assign a meter")).toBeInTheDocument();
  });
});
