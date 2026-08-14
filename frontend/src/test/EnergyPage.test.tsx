import "./componentTestHarness";
import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import EnergyPage from "../pages/EnergyPage";
import { api } from "../api";
import {
  energyForecast,
  energyMeterDetail,
  energyOverview,
  wrap,
} from "./componentTestHarness";

describe("energy page", () => {
  it("renders EnergyPage", async () => {
    wrap(<EnergyPage />);
    expect(await screen.findByText("Home use")).toBeInTheDocument();
    expect(screen.getByText("Where power is going")).toBeInTheDocument();
    expect(await screen.findByRole("region", { name: "Energy usage forecast" })).toBeInTheDocument();
    expect(screen.getByText("8.40 kWh")).toBeInTheDocument();
    expect(screen.getByRole("region", { name: "Energy tariff" })).toHaveTextContent("Octopus Energy");
    expect(screen.getAllByText("£1.18")).toHaveLength(2);
  });
  it("labels Australian network prices in cents", async () => {
    vi.mocked(api.energyTariffSettings).mockResolvedValueOnce({
      provider: "ausgrid-residential",
      unit_rate_pence_per_kwh: null,
      standing_charge_pence_per_day: null,
      monthly_budget_pence: null,
      scheduled_rates: [],
    });
    vi.mocked(api.energyTariff).mockResolvedValueOnce({
      provider_id: "ausgrid-residential",
      provider_name: "Ausgrid residential network tariff",
      kind: "open_energy",
      currency: "AUD",
      unit_rate_minor_per_kwh: 32.516,
      standing_charge_minor_per_day: 50.855,
      estimated: false,
      status: "Network charges only; retailer charges are excluded.",
      rates: [],
      updated_at: new Date().toISOString(),
    });

    wrap(<EnergyPage />);
    const tariff = await screen.findByRole("region", { name: "Energy tariff" });
    expect(tariff).toHaveTextContent("32.52c/kWh");
    expect(tariff).toHaveTextContent("50.85c/day");
    expect(tariff).toHaveTextContent("Network charges only");
  });
  it("labels Spanish PVPC prices in euro cents", async () => {
    vi.mocked(api.energyTariffSettings).mockResolvedValueOnce({
      provider: "spain-pvpc",
      unit_rate_pence_per_kwh: null,
      standing_charge_pence_per_day: null,
      monthly_budget_pence: null,
      scheduled_rates: [],
    });
    vi.mocked(api.energyTariff).mockResolvedValueOnce({
      provider_id: "spain-pvpc",
      provider_name: "Spain PVPC",
      kind: "esios_pvpc",
      currency: "EUR",
      unit_rate_minor_per_kwh: 19.552,
      standing_charge_minor_per_day: 0,
      estimated: false,
      status: "PVPC active-energy price only; contracted-power charges and taxes are excluded.",
      rates: [],
      updated_at: new Date().toISOString(),
    });

    wrap(<EnergyPage />);
    const tariff = await screen.findByRole("region", { name: "Energy tariff" });
    expect(tariff).toHaveTextContent("19.55c/kWh");
    expect(tariff).toHaveTextContent("PVPC active-energy price only");
  });
  it("switches the usage forecast to cumulative estimated cost", async () => {
    wrap(<EnergyPage />);
    await userEvent.click(await screen.findByRole("button", { name: "Cost" }));
    const forecast = screen.getByRole("region", { name: "Energy usage forecast" });
    expect(within(forecast).getByRole("img", { name: "Recorded and estimated cost for My Home across 24 hours" })).toBeInTheDocument();
    expect(within(forecast).getByLabelText("Graph data legend")).toHaveTextContent("RecordedEstimated");
    expect(within(forecast).getByText("24.50p/kWh")).toBeInTheDocument();
    expect(within(forecast).getByText("£2.06")).toBeInTheDocument();
    expect(within(forecast).getByText("£14.41")).toBeInTheDocument();
    expect(within(forecast).getByText("£61.74")).toBeInTheDocument();
  });
  it("switches the forecast graph between 24-hour, 7-day, and 30-day projections", async () => {
    wrap(<EnergyPage />);
    const forecast = await screen.findByRole("region", { name: "Energy usage forecast" });
    await userEvent.click(within(forecast).getByRole("button", { name: "7d" }));
    expect(within(forecast).getByRole("img", { name: "Recorded and estimated power for My Home across 7 days" })).toBeInTheDocument();
    expect(forecast).toHaveTextContent("Recorded until now, estimated only after now · 7 days");
    await userEvent.click(within(forecast).getByRole("button", { name: "Cost" }));
    await userEvent.click(within(forecast).getByRole("button", { name: "30d" }));
    expect(within(forecast).getByRole("img", { name: "Recorded and estimated cost for My Home across 30 days" })).toBeInTheDocument();
    expect(forecast).toHaveTextContent("Recorded until now, estimated only after now · 30 days");
  });
  it("offers whole-home and room forecasts in a compact area picker without meter scopes", async () => {
    wrap(<EnergyPage />);
    const forecast = await screen.findByRole("region", { name: "Energy usage forecast" });
    const area = within(forecast).getByRole("combobox", { name: "Forecast area" });
    expect(within(area).getAllByRole("option").map((option) => option.textContent)).toEqual(["Whole home", "Lounge"]);
    expect(within(area).queryByRole("option", { name: "Network Rack" })).not.toBeInTheDocument();

    await userEvent.selectOptions(area, "r1");
    expect(within(forecast).getByRole("img", { name: "Recorded and estimated power for Lounge across 24 hours" })).toBeInTheDocument();
  });
  it("falls back to the complete electricity price cap when no rate is saved", async () => {
    vi.mocked(api.energyTariffSettings).mockResolvedValueOnce({
      provider: null,
      unit_rate_pence_per_kwh: null,
      standing_charge_pence_per_day: null,
      monthly_budget_pence: null,
      scheduled_rates: [],
    });
    wrap(<EnergyPage />);
    const tariff = await screen.findByRole("region", { name: "Energy tariff" });
    expect(tariff).toHaveTextContent("Price cap fallback");
    expect(tariff).toHaveTextContent("Price cap · Jul–Sep 2026");
    expect(tariff).toHaveTextContent("26.11p/kWh");
    expect(tariff).toHaveTextContent("57.19p/day");
    expect(tariff).toHaveTextContent("£1.83");
    expect(tariff).toHaveTextContent("£2.77");
  });
  it("opens source and load details on EnergyPage", async () => {
    wrap(<EnergyPage />);
    await userEvent.click(await screen.findByRole("button", { name: /Solar/ }));
    expect(screen.getByRole("region", { name: "Solar generation details" })).toBeInTheDocument();
    expect(screen.getByText("No solar meters or panels are reporting yet.")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: /Grid/ }));
    expect(screen.getByRole("region", { name: "Grid connection details" })).toHaveTextContent("Calculated");
    expect(screen.getByRole("region", { name: "Grid connection details" })).toHaveTextContent("calculating the balance");

    await userEvent.click(screen.getByRole("button", { name: "Show details for Network Rack" }));
    expect(screen.getByRole("button", { name: "Hide details for Network Rack" })).toHaveAttribute("aria-expanded", "true");
    expect(screen.getByText("1.20 kWh")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "View history and forecast" }));
    const meterDetail = await screen.findByRole("dialog", { name: "Network Rack energy meter details" });
    expect(meterDetail).toHaveTextContent("Recorded and predicted");
    expect(meterDetail).toHaveTextContent("Recorded always-on baseline");
    expect(meterDetail).toHaveTextContent("Recording source was unavailable");
    expect(meterDetail).toHaveTextContent("Recording coverage96%");
    expect(api.energyMeterDetail).toHaveBeenCalledWith("rack", "24h");
    await userEvent.click(within(meterDetail).getByRole("button", { name: "7d" }));
    await waitFor(() => expect(api.energyMeterDetail).toHaveBeenCalledWith("rack", "7d"));
  });
  it("retains the meter chart while a different range loads", async () => {
    let resolveSevenDays!: (detail: typeof energyMeterDetail) => void;
    vi.mocked(api.energyMeterDetail).mockImplementation((_deviceId, range) =>
      range === "7d"
        ? new Promise((resolve) => {
            resolveSevenDays = resolve;
          })
        : Promise.resolve(energyMeterDetail),
    );
    wrap(<EnergyPage />);
    await userEvent.click(await screen.findByRole("button", { name: "Show details for Network Rack" }));
    await userEvent.click(screen.getByRole("button", { name: "View history and forecast" }));
    const meterDetail = await screen.findByRole("dialog", { name: "Network Rack energy meter details" });
    const initialChart = within(meterDetail).getByRole("img", { name: "Power history for Network Rack" });
    const chartHost = initialChart.closest(".ts-chart-host");

    await userEvent.click(within(meterDetail).getByRole("button", { name: "7d" }));

    expect(within(meterDetail).getByRole("img", { name: "Power history for Network Rack" }).closest(".ts-chart-host")).toBe(chartHost);
    expect(meterDetail.firstElementChild).toHaveAttribute("aria-busy", "true");

    await act(async () => {
      resolveSevenDays({ ...energyMeterDetail, range: "7d" });
    });

    await waitFor(() => expect(meterDetail.firstElementChild).toHaveAttribute("aria-busy", "false"));
    expect(within(meterDetail).getByRole("img", { name: "Power history for Network Rack" }).closest(".ts-chart-host")).toBe(chartHost);
  });
  it("keeps an unavailable recorded energy total unknown", async () => {
    vi.mocked(api.energy).mockResolvedValueOnce({
      ...energyOverview,
      energy_today_kwh: null,
      measured_consumption_w: energyOverview.home_consumption_w,
      estimated_consumption_w: 0,
    });

    wrap(<EnergyPage />);

    expect(await screen.findByText("Recorded cost")).toHaveTextContent("Recorded cost");
    expect(screen.getByText("Recorded cost").parentElement).toHaveTextContent("Recorded cost—");
    expect(screen.getAllByText("Recorded today")[0].parentElement).toHaveTextContent("Recorded today—");
    expect(screen.getByRole("button", { name: /Home use/ })).toHaveTextContent("No complete energy total yet");
  });
  it("does not report a zero forecast peak when every point is missing", async () => {
    const missingPoint = {
      timestamp: "2026-08-12T10:00:00Z",
      power_w: null,
      measured_power_w: null,
      estimated_power_w: null,
      lower_power_w: null,
      upper_power_w: null,
      duration_hours: 1,
      recording_state: "missing" as const,
      missing_reason: "database_unavailable" as const,
    };
    vi.mocked(api.energyForecast).mockResolvedValueOnce({
      ...energyForecast,
      home: {
        ...energyForecast.home,
        points: [missingPoint],
        points_7d: [missingPoint],
        points_30d: [missingPoint],
      },
      rooms: [],
      meters: [],
    });

    wrap(<EnergyPage />);

    expect((await screen.findByText("Peak expected")).parentElement).toHaveTextContent("Peak expected —");
    expect(screen.getByText(/Gap · Recording database was unavailable/)).toBeInTheDocument();
  });
  it("shows incomplete aggregate recordings on the same solid recorded series", async () => {
    const partialPoint = {
      timestamp: "2026-08-12T10:00:00Z",
      power_w: null,
      measured_power_w: null,
      known_power_w: 42,
      recorded_coverage_percent: 50,
      estimated_power_w: null,
      lower_power_w: null,
      upper_power_w: null,
      duration_hours: 1,
      recording_state: "missing" as const,
      missing_reason: "device_unavailable" as const,
    };
    vi.mocked(api.energyForecast).mockResolvedValueOnce({
      ...energyForecast,
      home: { ...energyForecast.home, points: [partialPoint] },
      rooms: [],
      meters: [],
    });

    wrap(<EnergyPage />);

    const forecast = await screen.findByRole("region", { name: "Energy usage forecast" });
    const legend = within(forecast).getByLabelText("Graph data legend");
    expect(legend).toHaveTextContent("Recorded");
    expect(legend).not.toHaveTextContent("Known recorded load");
    expect(legend).not.toHaveTextContent("Gap · Device was unavailable");
    expect(forecast).toHaveTextContent("recorded line uses available meters");
    expect(forecast).toHaveTextContent("Unavailable devices remain unknown");
  });
  it("onboards a downstream power meter with its authoritative parent", async () => {
    vi.mocked(api.energyMeterTopology).mockResolvedValueOnce({
      config_writable: true,
      meters: [
        { device_id: "child", name: "Desk monitor", room_name: "Office", power_w: 40, available: true },
        { device_id: "parent", name: "Office power board", room_name: "Office", power_w: 100, available: true },
      ],
      links: [],
      setups: [{ device_id: "parent", placement: "circuit", label: "Office power board" }],
      quality: [
        { device_id: "child", status: "new", first_recorded_at: null, last_recorded_at: null, recording_coverage_percent: 0, suggested_parent: { parent_device_id: "parent", parent_name: "Office power board", confidence_percent: 92, reason: "Its readings contain this load." } },
        { device_id: "parent", status: "ready", first_recorded_at: "2026-08-11T10:00:00Z", last_recorded_at: "2026-08-12T10:00:00Z", recording_coverage_percent: 100, suggested_parent: null },
      ],
      coverage: { score_percent: 65, live_measured_percent: 100, modelled_percent: 0, recording_coverage_percent: 50, assigned_percent: 71, unknown_power_w: 40, issues: [{ code: "new_meter", severity: "info", title: "New meter needs setup", detail: "Choose what Desk monitor measures.", device_id: "child" }] },
    });
    wrap(<EnergyPage />);
    const setup = await screen.findByRole("region", { name: "Meter setup and coverage" });
    expect(within(setup).getByText("1 new meter ready to set up")).toBeInTheDocument();
    expect(within(setup).getByLabelText("Desk monitor parent meter")).not.toBeVisible();
    await userEvent.click(within(setup).getByLabelText("Review meter setup and data checks"));
    await userEvent.selectOptions(within(setup).getByLabelText("Desk monitor parent meter"), "parent");
    await userEvent.click(within(setup).getByRole("button", { name: "Save setup" }));
    expect(api.setupEnergyMeter).toHaveBeenCalledWith("child", {
      placement: "appliance",
      label: "Desk monitor",
      parent_device_id: "parent",
    });
  });
  it("saves a manual power provider and unit rate", async () => {
    wrap(<EnergyPage />);
    const tariff = await screen.findByRole("region", { name: "Energy tariff" });
    expect(within(tariff).getByLabelText("Power provider")).not.toBeVisible();
    await userEvent.click(within(tariff).getByLabelText("Edit tariff and budget"));
    const provider = within(tariff).getByLabelText("Power provider");
    const rate = within(tariff).getByLabelText("Unit rate (p/kWh)");
    await userEvent.clear(provider);
    await userEvent.type(provider, "British Gas");
    await userEvent.clear(rate);
    await userEvent.type(rate, "27.15");
    await userEvent.click(within(tariff).getByRole("button", { name: "Save plan" }));
    expect(api.updateEnergyTariffSettings).toHaveBeenCalledWith({
      provider: "British Gas",
      unit_rate_pence_per_kwh: 27.15,
      standing_charge_pence_per_day: 0,
      monthly_budget_pence: null,
      scheduled_rates: [],
    });
  });
  it("saves a monthly budget and scheduled off-peak rate", async () => {
    wrap(<EnergyPage />);
    const tariff = await screen.findByRole("region", { name: "Energy tariff" });
    await userEvent.click(within(tariff).getByLabelText("Edit tariff and budget"));
    await userEvent.type(within(tariff).getByLabelText("Monthly budget (£)"), "120");
    await userEvent.click(within(tariff).getByRole("button", { name: "Add period" }));
    await userEvent.click(within(tariff).getByRole("button", { name: "Save plan" }));
    expect(api.updateEnergyTariffSettings).toHaveBeenCalledWith(expect.objectContaining({
      monthly_budget_pence: 12_000,
      scheduled_rates: [expect.objectContaining({
        label: "Off peak",
        start_minute: 30,
        end_minute: 330,
        unit_rate_minor_per_kwh: 10,
      })],
    }));
  });
});
