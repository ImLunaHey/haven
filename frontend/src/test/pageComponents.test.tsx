import "./componentTestHarness";
import { screen, waitFor, within } from "@testing-library/react";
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
import { cap, data, genericCamera, light, lounge, mediaOverview, metadata, networkOverview, protectCamera, protectEvent, wrap } from "./componentTestHarness";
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
    await userEvent.click(screen.getByRole("button", { name: "Raise target temperature" }));
    expect(api.command).toHaveBeenCalledWith("climate", "target", 21.5);
  });
  it("renders Devices without sensor buttons", () => {
    wrap(<Devices data={{ ...data, home: { ...data.home, rooms: [lounge] } }} />);
    expect(
      screen.queryByRole("button", { name: /Turn .*Temperature/ }),
    ).not.toBeInTheDocument();
  });
  it("renders networking devices instead of internal PoE ports", async () => {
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
    expect(
      await screen.findByRole("heading", { name: "Cloud Gateway" }),
    ).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Open Cloud Gateway details" }));
    expect(screen.getByRole("dialog", { name: "Cloud Gateway" })).toBeInTheDocument();
    expect(screen.queryByText("UniFi PoE · Port 1")).not.toBeInTheDocument();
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
    expect(screen.getByText("Usage by device")).toBeInTheDocument();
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
    const dialog = screen.getByRole("dialog", { name: "Balcony camera" });
    expect(dialog).toHaveTextContent("2688×1512 · 30fps");
    expect(dialog).toHaveTextContent("Lounge Switch");
    expect(dialog).toHaveTextContent("G5 Flex");
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
  it("shows generic camera provenance without unsupported Protect controls", () => {
    wrap(<CameraDetailModal camera={genericCamera} onClose={vi.fn()} />);
    const dialog = screen.getByRole("dialog", { name: "Hallway camera" });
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
    expect(screen.getByRole("dialog", { name: "person" })).toBeInTheDocument();
  });
  it("filters live clients on NetworkPage", async () => {
    wrap(<NetworkPage />);
    expect(
      await screen.findByRole("heading", { name: "Cloud Gateway" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Apple TV" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("row", { name: "Open Apple TV details" }));
    expect(screen.getByRole("dialog", { name: "Apple TV" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    await userEvent.click(screen.getByRole("button", { name: /wireless/i }));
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
  it("changes HistoryPage range", async () => {
    wrap(<HistoryPage rooms={[lounge]} />);
    await userEvent.click(screen.getByRole("button", { name: "7 days" }));
    await waitFor(() =>
      expect(api.history).toHaveBeenCalledWith("temperature", "7d"),
    );
    await userEvent.click(screen.getByRole("button", { name: "Lifetime" }));
    await waitFor(() =>
      expect(api.history).toHaveBeenCalledWith("temperature", "lifetime"),
    );
  });
  it("renders SettingsPage health", async () => {
    wrap(<SettingsPage connected rooms={[lounge]} />);
    expect(await screen.findByText("Operational")).toBeInTheDocument();
  });
});
