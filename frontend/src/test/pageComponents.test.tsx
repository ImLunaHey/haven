import "./componentTestHarness";
import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import AutomationToggle from "../components/AutomationToggle";
import Dashboard from "../pages/Dashboard";
import Rooms from "../pages/Rooms";
import RoomDetail from "../pages/RoomDetail";
import Devices from "../pages/Devices";
import AutomationsPage from "../pages/AutomationsPage";
import ScenesPage from "../pages/ScenesPage";
import EnergyPage from "../pages/EnergyPage";
import HistoryPage from "../pages/HistoryPage";
import ServicesPage from "../pages/ServicesPage";
import SettingsPage from "../pages/SettingsPage";
import LoginPage from "../pages/LoginPage";
import NetworkPage from "../pages/NetworkPage";
import CameraCard from "../components/CameraCard";
import CameraDetailModal from "../components/CameraDetailModal";
import CameraRecordingControls from "../components/CameraRecordingControls";
import CameraLivePreview from "../components/CameraLivePreview";
import CameraEventTimeline from "../components/CameraEventTimeline";
import CameraEventModal from "../components/CameraEventModal";
import MediaActivityCard from "../components/MediaActivityCard";
import MediaSessionCard from "../components/MediaSessionCard";
import MediaAutomationSetup from "../components/MediaAutomationSetup";
import ZigbeeCommissioningPanel from "../components/ZigbeeCommissioningPanel";
import ZigbeeBackupControls from "../components/ZigbeeBackupControls";
import DeviceFirmwareUpdate from "../components/DeviceFirmwareUpdate";
import DeviceAutomationSuggestionsModal from "../components/DeviceAutomationSuggestionsModal";
import CamerasPage from "../pages/CamerasPage";
import MediaPage from "../pages/MediaPage";
import { api } from "../api";
import type { CameraEvent, Device } from "../types";
import { cap, data, energyForecast, energyOverview, genericCamera, light, lounge, mediaOverview, metadata, networkOverview, protectCamera, protectEvent, wrap } from "./componentTestHarness";
describe("page components", () => {
  it("submits LoginPage credentials through the auth mutation", async () => {
    wrap(<LoginPage />);
    await userEvent.type(screen.getByLabelText("Username"), "luna");
    await userEvent.type(screen.getByLabelText("Password"), "secret");
    await userEvent.click(screen.getByRole("button", { name: /Enter Haven/ }));
    await waitFor(() => expect(api.login).toHaveBeenCalledWith("luna", "secret"));
  });
  it("renders Dashboard and opens notifications", async () => {
    const fn = vi.fn();
    wrap(<Dashboard data={data} onNotifications={fn} />);
    await userEvent.click(
      screen.getByRole("button", { name: "Open notifications" }),
    );
    expect(fn).toHaveBeenCalled();
    expect(screen.getByRole("heading", { name: "Everything is settled" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "1 active automation" })).toBeInTheDocument();
    expect(screen.getByText("Around your home")).toBeInTheDocument();
  });
  it("shows home-wide feeds in Services instead of a room", () => {
    const service = { ...light, id: "github-service", room_id: null, name: "nixos-configs", capabilities: [cap("issues", "count", 12)] };
    wrap(<ServicesPage data={{ ...data, home: { ...data.home, services: [service] } }} />);

    expect(screen.getByRole("heading", { name: "Services" })).toBeInTheDocument();
    expect(screen.getByText("nixos-configs")).toBeInTheDocument();
    expect(screen.getByText("Connected services").parentElement).toHaveTextContent("1Connected services");
  });
  it("shows active Jellyfin playback on the home screen", async () => {
    wrap(<MediaActivityCard />);
    expect(await screen.findByText("Now playing")).toBeInTheDocument();
    expect(screen.getByText("Arrival")).toBeInTheDocument();
    expect(screen.getByText(/Apple TV/)).toBeInTheDocument();
  });
  it("renders a detailed Jellyfin player card and sends playback controls", async () => {
    wrap(<MediaSessionCard session={mediaOverview.sessions[0]} />);
    expect(screen.getByRole("heading", { name: "Arrival" })).toBeInTheDocument();
    expect(screen.getByText("playing")).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "Arrival artwork" })).toHaveAttribute("src", "/api/media/items/movie/image?width=264");
    await userEvent.click(screen.getByRole("button", { name: "Pause Apple TV" }));
    expect(api.mediaCommand).toHaveBeenCalledWith("media-session", { type: "pause" });
  });
  it("renders the Media page and automation path", async () => {
    wrap(<MediaPage />);
    expect(await screen.findByText("Playback aware")).toBeInTheDocument();
    expect(await screen.findByRole("heading", { name: "Arrival" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Build automation" })).toHaveAttribute("href", "/automations");
    await userEvent.click(screen.getByRole("button", { name: "Library" }));
    expect(await screen.findByRole("img", { name: "Arrival artwork" })).toHaveAttribute("src", "/api/media/items/movie/image?width=480");
    await userEvent.click(screen.getByRole("button", { name: "Play Arrival" }));
    expect(api.mediaCommand).toHaveBeenCalledWith("media-session", { type: "play_item", item_id: "movie" });
  });
  it("installs an automated movie-night routine from real scenes and players", async () => {
    wrap(<MediaAutomationSetup />);
    await screen.findByRole("option", { name: "Apple TV" });
    await waitFor(() => expect(screen.getByRole("button", { name: "Automate movie night" })).toBeEnabled());
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Attention scene" }), "scene");
    await userEvent.click(screen.getByRole("button", { name: "Automate movie night" }));
    await waitFor(() => expect(api.createMediaAutomationPreset).toHaveBeenCalledWith({
      scene_id: "scene",
      attention_scene_id: "scene",
      device_name: "Apple TV",
      camera_id: protectCamera.id,
    }));
  });
  it("opens native Zigbee pairing through the backend coordinator", async () => {
    wrap(<ZigbeeCommissioningPanel />);
    await userEvent.click(await screen.findByRole("button", { name: "Pair a device" }));
    expect(api.startZigbeeCommissioning).toHaveBeenCalledWith({ duration_seconds: 180 });
    expect(await screen.findByRole("button", { name: "Close pairing" })).toBeInTheDocument();
  });
  it("closes an active Zigbee pairing session", async () => {
    vi.mocked(api.zigbeeCommissioning).mockResolvedValueOnce({
      enabled: true,
      state: "commissioning",
      transport: "tcp://zigbee.local:6638",
      channel: 15,
      session_id: "pairing-session",
      permit_join_until: new Date(Date.now() + 120_000).toISOString(),
      discovered_devices: 1,
      detail: "Pairing is open.",
    });
    wrap(<ZigbeeCommissioningPanel />);
    await userEvent.click(await screen.findByRole("button", { name: "Close pairing" }));
    expect(api.stopZigbeeCommissioning).toHaveBeenCalledOnce();
    expect(await screen.findByRole("button", { name: "Pair a device" })).toBeInTheDocument();
  });
  it("requires a second explicit action before replacing a failed Zigbee network", async () => {
    vi.mocked(api.zigbeeCommissioning).mockResolvedValueOnce({
      enabled: true,
      state: "error",
      transport: "tcp://zigbee.local:6638",
      channel: 15,
      session_id: null,
      permit_join_until: null,
      discovered_devices: 0,
      detail: "The radio does not contain a network.",
    });
    wrap(<ZigbeeCommissioningPanel />);
    await userEvent.click(await screen.findByRole("button", { name: "Create network" }));
    expect(api.createZigbeeNetwork).not.toHaveBeenCalled();
    expect(screen.getByText(/devices on that network would need pairing again/i)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Replace and create" }));
    expect(api.createZigbeeNetwork).toHaveBeenCalledWith({
      confirmation: "CREATE NEW ZIGBEE NETWORK",
    });
  });
  it("requires confirmation before restoring a Zigbee radio recovery copy", async () => {
    wrap(<ZigbeeBackupControls />);
    expect(await screen.findByText(/A1B2C3D4E5F6/)).toBeInTheDocument();
    const file = new File(["{}"], "radio.json", { type: "application/json" });
    await userEvent.upload(screen.getByLabelText("Choose Zigbee network backup"), file);

    expect(api.restoreZigbeeNetwork).not.toHaveBeenCalled();
    expect(screen.getByText(/replaces the network on this coordinator/i)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Restore network" }));
    await waitFor(() => expect(api.restoreZigbeeNetwork).toHaveBeenCalledWith(file));
  });
  it("validates and offers native Zigbee firmware from the device modal control", async () => {
    const zigbeeLight: Device = {
      ...light,
      metadata: { ...light.metadata, protocol: "zigbee", integration: "native_zigbee" },
    };
    wrap(<DeviceFirmwareUpdate device={zigbeeLight} />);
    expect(await screen.findByText("No firmware update is active.")).toBeInTheDocument();
    const image = new File([new Uint8Array(56)], "lamp.ota", { type: "application/octet-stream" });
    await userEvent.upload(screen.getByLabelText("Choose Zigbee OTA image"), image);
    await userEvent.click(screen.getByRole("button", { name: "Offer update" }));

    await waitFor(() => expect(api.startZigbeeOta).toHaveBeenCalledWith(light.id, image));
    expect(await screen.findByRole("button", { name: "Cancel offer" })).toBeInTheDocument();
  });
  it("installs a capability-aware automation after onboarding", async () => {
    wrap(<DeviceAutomationSuggestionsModal deviceId="presence" deviceName="Presence sensor" onClose={vi.fn()} />);
    await userEvent.click(await screen.findByRole("button", { name: "Add automation: Turn lights off automatically" }));
    expect(api.installDeviceAutomationSuggestion).toHaveBeenCalledWith("presence", "occupancy_lights");
    expect(await screen.findByRole("button", { name: "Add automation: Turn lights off automatically" })).toHaveTextContent("Added");
  });
  it("lets onboarding finish when no safe automation applies", async () => {
    vi.mocked(api.deviceAutomationSuggestions).mockResolvedValueOnce([]);
    const onClose = vi.fn();
    wrap(<DeviceAutomationSuggestionsModal deviceId="remote" deviceName="Remote" onClose={onClose} />);
    expect(await screen.findByText(/no safe one-tap routines/i)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
  it("renders Dashboard when real rooms have no climate sensors yet", () => {
    wrap(
      <Dashboard
        data={{
          home: {
            ...data.home,
            rooms: [
              {
                id: "real-lounge",
                area_id: "inside",
                name: "Lounge",
                devices: [],
              },
            ],
          },
          scenes: [],
          automations: [],
        }}
        onNotifications={vi.fn()}
      />,
    );
    expect(screen.queryByText("—")).not.toBeInTheDocument();
    expect(screen.getByText("Rooms will appear here as devices begin reporting.")).toBeInTheDocument();
  });
  it("renders Rooms", () => {
    wrap(<Rooms home={{ ...data.home, rooms: [lounge] }} />);
    expect(screen.getByText(/room by room/i)).toBeInTheDocument();
  });
  it("controls RoomDetail target", async () => {
    wrap(
      <Routes>
        <Route path="/rooms/:id" element={<RoomDetail data={data} />} />
      </Routes>,
      "/rooms/r1",
    );
    const roomPower = screen.getByLabelText("Room power use");
    await waitFor(() => expect(roomPower).toHaveTextContent("Power 204 W"));
    expect(roomPower).toHaveAttribute("title", "195 W measured · 9 W estimated · 4.82 kWh recorded today");
    await userEvent.click(screen.getByRole("button", { name: "Raise target temperature" }));
    expect(api.command).toHaveBeenCalledWith("climate", "target", 21.5);
  });
  it("does not present an unmetered room as zero power", async () => {
    vi.mocked(api.energy).mockResolvedValueOnce({ ...energyOverview, rooms: [] });
    wrap(
      <Routes>
        <Route path="/rooms/:id" element={<RoomDetail data={data} />} />
      </Routes>,
      "/rooms/r1",
    );

    await waitFor(() => expect(screen.getByLabelText("Room power use")).toHaveTextContent("Power not metered"));
  });
  it("labels retained room sensor values instead of presenting them as live", async () => {
    const staleLounge = {
      ...lounge,
      devices: lounge.devices.map((device) =>
        device.id === "temp" || device.id === "humidity"
          ? { ...device, available: false }
          : device,
      ),
    };
    wrap(
      <Routes>
        <Route path="/rooms/:id" element={<RoomDetail data={{ ...data, home: { ...data.home, rooms: [staleLounge] } }} />} />
      </Routes>,
      "/rooms/r1",
    );

    expect(screen.getAllByText("Last recorded").length).toBeGreaterThanOrEqual(3);
    expect(screen.getByRole("button", { name: /Temperature: 22.1°C, last recorded/i })).toBeInTheDocument();
  });
  it("renders Devices without sensor buttons", () => {
    wrap(<Devices data={{ ...data, home: { ...data.home, rooms: [lounge] } }} />);
    expect(
      screen.queryByRole("button", { name: /Turn .*Temperature/ }),
    ).not.toBeInTheDocument();
  });
  it("keeps internal PoE readings out of the device inventory", () => {
    const portMeter: Device = {
      id: "poe-port",
      room_id: lounge.id,
      name: "UniFi PoE · Port 1",
      available: true,
      metadata: {
        ...metadata,
        integration: "unifi",
        address: "unifi-poe:switch:1",
      },
      capabilities: [cap("poe-power", "power", 8, "W")],
    };
    wrap(<Devices data={{ ...data, home: { ...data.home, rooms: [{ ...lounge, devices: [portMeter] }] } }} />);
    expect(screen.queryByText("UniFi PoE · Port 1")).not.toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "No devices match this view" })).toBeInTheDocument();
  });
  it("searches and filters the device inventory", async () => {
    wrap(<Devices data={{ ...data, home: { ...data.home, rooms: [lounge] } }} />);
    await userEvent.type(screen.getByRole("textbox", { name: "Search devices" }), "missing device");
    expect(screen.getByRole("heading", { name: "No devices match this view" })).toBeInTheDocument();
    await userEvent.clear(screen.getByRole("textbox", { name: "Search devices" }));
    await userEvent.click(within(screen.getByRole("group", { name: "Device type filter" })).getByRole("button", { name: "energy" }));
    expect(screen.getByRole("button", { name: "Open Energy Monitor details" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Open Temperature details" })).not.toBeInTheDocument();
  });
  it("operates AutomationsPage controls", async () => {
    wrap(<AutomationsPage data={data} reload={vi.fn()} />);
    expect(screen.getByText("Lamp rule")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Run now" }));
    expect(api.runAutomation).toHaveBeenCalledWith("automation");
    await userEvent.click(screen.getByRole("button", { name: /Disable Lamp rule/ }));
    expect(api.updateAutomation).toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: /Delete Lamp rule/ }));
    expect(api.deleteAutomation).toHaveBeenCalledWith("automation");
  });
  it("renders an accessible automation toggle with stable visual state", async () => {
    const onChange = vi.fn();
    const { rerender } = wrap(
      <AutomationToggle enabled name="Morning routine" disabled={false} onChange={onChange} />,
    );
    const toggle = screen.getByRole("button", { name: "Disable Morning routine" });
    expect(toggle).toHaveAttribute("aria-pressed", "true");
    expect(toggle).toHaveAttribute("data-enabled", "true");
    await userEvent.click(toggle);
    expect(onChange).toHaveBeenCalledOnce();

    rerender(
      <QueryClientProvider client={new QueryClient()}>
        <MemoryRouter>
          <AutomationToggle enabled={false} name="Morning routine" disabled onChange={onChange} />
        </MemoryRouter>
      </QueryClientProvider>,
    );
    expect(screen.getByRole("button", { name: "Enable Morning routine" })).toBeDisabled();
  });
  it("shows automation condition counts in rule summaries", () => {
    wrap(
      <AutomationsPage
        data={{
          ...data,
          automations: [
            {
              ...data.automations[0],
              conditions: [
                {
                  type: "capability_comparison",
                  left_capability_id: "outside-temperature",
                  operator: "less_than",
                  right_capability_id: "temperature",
                  margin: 2,
                },
              ],
            },
          ],
        }}
        reload={vi.fn()}
      />,
    );
    expect(screen.getByText(/AND 1 condition/)).toBeInTheDocument();
  });
  it("activates ScenesPage", async () => {
    wrap(<ScenesPage data={data} />);
    await userEvent.click(screen.getByRole("button", { name: "Activate Movie Night" }));
    expect(api.activateScene).toHaveBeenCalledWith("scene");
  });
  it("opens and deletes scenes from ScenesPage", async () => {
    vi.spyOn(window, "confirm").mockReturnValue(true);
    wrap(<ScenesPage data={data} />);
    await userEvent.click(screen.getByRole("button", { name: "Edit Movie Night" }));
    expect(screen.getByRole("heading", { name: "Edit scene" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Delete Movie Night" }));
    expect(api.deleteScene).toHaveBeenCalledWith("scene");
  });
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
  it("renders a camera live preview from Haven's local proxy", () => {
    wrap(<CameraLivePreview cameraId={protectCamera.id} cameraName={protectCamera.name} online />);
    expect(screen.getByRole("img", { name: "Balcony camera live preview" })).toHaveAttribute("src", expect.stringContaining("/api/cameras/protect-camera/snapshot"));
  });
  it("uses a continuous MJPEG source without snapshot polling", () => {
    wrap(<CameraLivePreview cameraId={genericCamera.id} cameraName={genericCamera.name} online streamUrl={genericCamera.live_stream_url} />);
    expect(screen.getByRole("img", { name: "Hallway camera live preview" })).toHaveAttribute("src", genericCamera.live_stream_url);
  });
  it("changes Protect recording through the backend", async () => {
    wrap(<CameraRecordingControls camera={protectCamera} />);
    await userEvent.click(screen.getByRole("button", { name: "Detections" }));
    expect(api.updateCameraRecording).toHaveBeenCalledWith(protectCamera.id, {
      mode: "detections",
      motion_detection: true,
    });
  });
  it("opens camera details from a camera card", async () => {
    const onOpen = vi.fn();
    wrap(<CameraCard camera={protectCamera} onOpen={onOpen} />);
    await userEvent.click(screen.getByRole("button", { name: "Open Balcony camera details" }));
    expect(onOpen).toHaveBeenCalledOnce();
    expect(screen.getByText("4.2 W")).toBeInTheDocument();
  });
  it("shows reconciled Protect and network details in the camera modal", async () => {
    const onClose = vi.fn();
    wrap(<CameraDetailModal camera={protectCamera} onClose={onClose} />);
    const dialog = screen.getByRole("region", { name: "Balcony camera" });
    expect(dialog).toHaveTextContent("2688×1512 · 30fps");
    expect(dialog).toHaveTextContent("Lounge Switch");
    expect(dialog).toHaveTextContent("G5 Flex");
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
  it("shows generic camera provenance without unsupported Protect controls", () => {
    wrap(<CameraDetailModal camera={genericCamera} onClose={vi.fn()} />);
    const dialog = screen.getByRole("region", { name: "Hallway camera" });
    expect(dialog).toHaveTextContent("Live MJPEG");
    expect(dialog).toHaveTextContent("Direct local HTTP");
    expect(within(dialog).queryByRole("heading", { name: "Recording" })).not.toBeInTheDocument();
    expect(dialog).not.toHaveTextContent("Protect diagnostics");
  });
  it("filters and opens camera timeline events", async () => {
    const onSelect = vi.fn();
    const systemEvent: CameraEvent = { ...protectEvent, id: "system-event", kind: "camera_connected", detections: [], has_thumbnail: false, has_clip: false };
    wrap(<CameraEventTimeline events={[protectEvent, systemEvent]} loading={false} onSelect={onSelect} />);
    await userEvent.click(screen.getByRole("button", { name: /detections/i }));
    expect(screen.getByText("person")).toBeInTheDocument();
    expect(screen.queryByText("camera connected")).not.toBeInTheDocument();
    await userEvent.click(screen.getByText("person"));
    expect(onSelect).toHaveBeenCalledWith(protectEvent);
  });
  it("plays retained camera events through Haven's media proxy", async () => {
    const onClose = vi.fn();
    const { container } = wrap(<CameraEventModal event={protectEvent} onClose={onClose} />);
    const video = container.querySelector("video");
    expect(video).toHaveAttribute("src", "/api/camera-events/protect-event/clip");
    expect(video).toHaveAttribute("poster", expect.stringContaining("/api/camera-events/protect-event/thumbnail"));
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
  it("renders the dedicated CamerasPage", async () => {
    wrap(<CamerasPage />);
    expect(await screen.findByRole("heading", { name: "Balcony camera" })).toBeInTheDocument();
    expect(screen.getByText("1/1 online")).toBeInTheDocument();
    expect(screen.getAllByText("4.2 W")).toHaveLength(2);
    await userEvent.click(await screen.findByText("person"));
    expect(screen.getByRole("dialog", { name: "Camera event details" })).toBeInTheDocument();
  });
  it("does not turn an unavailable camera PoE reading into zero", async () => {
    vi.mocked(api.cameras).mockResolvedValueOnce([{ ...protectCamera, poe_power_w: null }]);

    wrap(<CamerasPage />);

    expect((await screen.findByText("Camera PoE")).parentElement).toHaveTextContent("—Camera PoE");
    expect(screen.queryByText("0.0 W")).not.toBeInTheDocument();
  });
  it("filters live clients on NetworkPage", async () => {
    wrap(<NetworkPage />);
    expect(await screen.findByRole("heading", { name: "Network infrastructure is settled" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Open Cloud Gateway details" }));
    expect(screen.getByRole("dialog", { name: "Cloud Gateway network details" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    await userEvent.click(screen.getByRole("button", { name: "Clients" }));
    expect(screen.getByRole("heading", { name: "Apple TV" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("row", { name: "Open Apple TV details" }));
    expect(screen.getByRole("dialog", { name: "Apple TV network details" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    await userEvent.click(within(screen.getByRole("group", { name: "Client connection filter" })).getByRole("button", { name: "wireless" }));
    expect(screen.getByText("No clients match this view.")).toBeInTheDocument();
  });
  it("keeps NetworkPage loading until its first UniFi snapshot arrives", async () => {
    vi.mocked(api.network).mockResolvedValueOnce({
      ...networkOverview,
      status: "starting",
      devices: [],
      clients: [],
    });

    wrap(<NetworkPage />);

    expect(await screen.findByLabelText("Loading network")).toBeInTheDocument();
    expect(screen.queryByText("0 visible now")).not.toBeInTheDocument();
  });
  it("keeps PoE and traffic unknown while network readings are unavailable", async () => {
    vi.mocked(api.network).mockResolvedValueOnce({ ...networkOverview, status: "error" });

    wrap(<NetworkPage />);

    expect(await screen.findByRole("heading", { name: "Live network readings are unavailable" })).toBeInTheDocument();
    expect(screen.getByText("PoE output").parentElement).toHaveTextContent("—PoE output");
    expect(screen.getByText("Live traffic").parentElement).toHaveTextContent("—Live traffic");
    expect(screen.getByText(/preserving the interruption as missing history/)).toBeInTheDocument();
  });
  it("changes HistoryPage range", async () => {
    wrap(<HistoryPage home={{ ...data.home, rooms: [lounge] }} />);
    await userEvent.click(screen.getByRole("button", { name: "7 days" }));
    await waitFor(() =>
      expect(api.history).toHaveBeenCalledWith("temperature", "7d"),
    );
    await userEvent.click(screen.getByRole("button", { name: "Lifetime" }));
    await waitFor(() =>
      expect(api.history).toHaveBeenCalledWith("temperature", "lifetime"),
    );
  });
  it("retains the History page chart while transitioned range data loads", async () => {
    const initialPoint = {
      capability_id: "temperature",
      timestamp: "2026-08-14T12:00:00Z",
      value: 22.1,
      recording_state: "recorded" as const,
      missing_reason: null,
      recovered_change: null,
    };
    let resolveThirtyDays!: (points: typeof initialPoint[]) => void;
    vi.mocked(api.history).mockImplementation((_capabilityId, range) =>
      range === "30d"
        ? new Promise((resolve) => {
            resolveThirtyDays = resolve;
          })
        : Promise.resolve([initialPoint]),
    );
    wrap(<HistoryPage home={{ ...data.home, rooms: [lounge] }} />);

    const initialChart = await screen.findByRole("img", { name: "temperature history" });
    const chartHost = initialChart.closest(".ts-chart-host");
    await userEvent.click(screen.getByRole("button", { name: "30 days" }));

    expect(screen.getByRole("img", { name: "temperature history" }).closest(".ts-chart-host")).toBe(chartHost);
    expect(screen.getByRole("status")).toHaveTextContent("Updating history…");

    await act(async () => {
      resolveThirtyDays([{ ...initialPoint, timestamp: "2026-07-15T12:00:00Z", value: 21.4 }]);
    });

    await waitFor(() => expect(screen.getByRole("button", { name: "30 days" })).toHaveAttribute("aria-pressed", "true"));
    expect(screen.getByRole("img", { name: "temperature history" }).closest(".ts-chart-host")).toBe(chartHost);
  });
  it("uses only recorded history for statistics and preserves missing reasons", async () => {
    vi.mocked(api.history).mockResolvedValueOnce([
      { capability_id: "temperature", timestamp: "2026-08-12T10:00:00Z", value: null, recording_state: "missing", missing_reason: "device_unavailable", recovered_change: null },
      { capability_id: "temperature", timestamp: "2026-08-12T10:15:00Z", value: 99, recording_state: "estimated", missing_reason: null, recovered_change: null },
    ]);

    wrap(<HistoryPage home={{ ...data.home, rooms: [lounge] }} />);

    expect(await screen.findByText("Gap · Device was unavailable")).toBeInTheDocument();
    expect(screen.getByText("Recorded average").parentElement).toHaveTextContent("—Recorded average");
    expect(screen.getByText("Recorded maximum").parentElement).toHaveTextContent("—Recorded maximum");
    expect(screen.getByText("Recorded minimum").parentElement).toHaveTextContent("—Recorded minimum");
    expect(screen.getByText("Recorded readings").parentElement).toHaveTextContent("0Recorded readings");
  });
  it("renders SettingsPage health", async () => {
    wrap(<SettingsPage connected data={{ ...data, home: { ...data.home, rooms: [lounge] } }} />);
    expect(await screen.findByText("Operational")).toBeInTheDocument();
    expect(screen.getByRole("navigation", { name: "Settings sections" })).toBeInTheDocument();
    expect(await screen.findByRole("heading", { name: "Connect real devices" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: /System/ }));
    expect(screen.getByText("Database")).toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: "Connect real devices" })).not.toBeInTheDocument();
  });
  it("opens virtual devices in the developer settings section", async () => {
    wrap(<SettingsPage connected data={{ ...data, home: { ...data.home, rooms: [lounge] } }} />, "/settings#virtual-devices");
    expect(await screen.findByRole("heading", { name: "Virtual device lab" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Developer/ })).toHaveAttribute("aria-current", "page");
  });
});
