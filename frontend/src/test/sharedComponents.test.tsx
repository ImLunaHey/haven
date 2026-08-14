import "./componentTestHarness";
import { fireEvent, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import Metric from "../components/Metric";
import MiniChart from "../components/MiniChart";
import Page from "../components/Page";
import RoomCard from "../components/RoomCard";
import DeviceRow from "../components/DeviceRow";
import DeviceDetailModal from "../components/DeviceDetailModal";
import SectionTitle from "../components/SectionTitle";
import SettingRow from "../components/SettingRow";
import ActivityFeed from "../components/ActivityFeed";
import HouseholdContextCard from "../components/HouseholdContextCard";
import HouseholdPresencePanel from "../components/HouseholdPresencePanel";
import AppearancePicker from "../components/AppearancePicker";
import ThemeProvider from "../ThemeProvider";
import LocalePicker from "../components/LocalePicker";
import ScheduleList from "../components/ScheduleList";
import NativeDiscovery from "../components/NativeDiscovery";
import NativeDiscoveryDevice from "../components/NativeDiscoveryDevice";
import NativeDiscoveryModal from "../components/NativeDiscoveryModal";
import AutomationEditor from "../components/AutomationEditor";
import DeviceCapabilityControl from "../components/DeviceCapabilityControl";
import CapabilityNumberControl from "../components/CapabilityNumberControl";
import CapabilityRangeControl from "../components/CapabilityRangeControl";
import CapabilitySelectControl from "../components/CapabilitySelectControl";
import CapabilityTextControl from "../components/CapabilityTextControl";
import CapabilityToggleControl from "../components/CapabilityToggleControl";
import CapabilityActionControl from "../components/CapabilityActionControl";
import AreaManager from "../components/AreaManager";
import CalendarPanel from "../components/CalendarPanel";
import ConversationPanel from "../components/ConversationPanel";
import TodoPanel from "../components/TodoPanel";
import WeatherPanel from "../components/WeatherPanel";
import BackupControls from "../components/BackupControls";
import SceneEditor from "../components/SceneEditor";
import NotFoundPage from "../pages/NotFoundPage";
import PlannerPage from "../pages/PlannerPage";
import NetworkDeviceCard from "../components/NetworkDeviceCard";
import NetworkClientModal from "../components/NetworkClientModal";
import NetworkClientTable from "../components/NetworkClientTable";
import NetworkPortGrid from "../components/NetworkPortGrid";
import NetworkDeviceModal from "../components/NetworkDeviceModal";
import VirtualDeviceLab from "../components/VirtualDeviceLab";
import NotificationPolicySettings from "../components/NotificationPolicySettings";
import NotificationDestinations from "../components/NotificationDestinations";
import { api } from "../api";
import { comfortLabel } from "../domain";
import type { Device, Room } from "../types";
import { cap, data, light, lounge, metadata, networkOverview, protectCamera, wrap } from "./componentTestHarness";
describe("shared components", () => {
  it("saves one rich policy for every notification destination", async () => {
    wrap(<NotificationPolicySettings />);
    await screen.findByLabelText("Default title");
    await userEvent.clear(screen.getByLabelText("Default title"));
    await userEvent.type(screen.getByLabelText("Default title"), "Apartment");
    await userEvent.selectOptions(screen.getByLabelText("Routine priority"), "high");
    await userEvent.click(screen.getByRole("button", { name: "Save behavior" }));
    await waitFor(() => expect(api.updateNotificationPolicy).toHaveBeenCalledWith(expect.objectContaining({ title: "Apartment", default_priority: "high" })));
  });

  it("tests a single configured notification destination", async () => {
    wrap(<NotificationDestinations />);
    expect(await screen.findByText("family-chat")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Test family-chat" }));
    await waitFor(() => expect(api.testNotificationDestination).toHaveBeenCalledWith("family-chat"));
  });

  it("manages brrr in the same destination list", async () => {
    wrap(<NotificationDestinations />);
    await screen.findByText("brrr");
    await userEvent.click(screen.getByRole("button", { name: "Edit brrr" }));
    expect(screen.getByRole("dialog", { name: "Edit brrr" })).toBeInTheDocument();
    expect(screen.getByLabelText("Webhook key")).toHaveValue("");
    expect(screen.getByText("Deliver native rich alerts to Apple devices through a brrr webhook key.")).toBeInTheDocument();
  });

  it("adds Discord without exposing a stored webhook when it is edited", async () => {
    wrap(<NotificationDestinations />);
    await screen.findByText("family-chat");
    await userEvent.click(screen.getByRole("button", { name: "Edit family-chat" }));
    expect(screen.getByLabelText("Webhook URL")).toHaveValue("");
    expect(screen.getByLabelText("Webhook URL")).toHaveAttribute("placeholder", "Configured — leave blank to keep");
    await userEvent.click(screen.getByRole("button", { name: "Close destination editor" }));
    expect(screen.queryByRole("dialog", { name: "Edit family-chat" })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Add" }));
    expect(screen.getByRole("dialog", { name: "Add notification destination" })).toBeInTheDocument();
    await userEvent.type(screen.getByLabelText("Destination name"), "night-watch");
    await userEvent.type(screen.getByLabelText("Webhook URL"), "https://discord.com/api/webhooks/id/token");
    await userEvent.click(screen.getByRole("button", { name: "Save destination" }));
    await waitFor(() => expect(api.upsertNotificationDestination).toHaveBeenCalledWith(
      "night-watch",
      expect.objectContaining({
        enabled: true,
        kind: "discord",
        base_url: "https://discord.com/api/webhooks/id/token",
      }),
    ));
  });

  it("creates and removes explicit virtual devices", async () => {
    const virtualLight: Device = {
      ...light,
      id: "virtual-light",
      name: "Test lamp",
      metadata: { ...light.metadata, protocol: "virtual", integration: "virtual" },
    };
    const virtualRoom: Room = { ...lounge, devices: [virtualLight] };
    vi.spyOn(window, "confirm").mockReturnValue(true);
    wrap(<VirtualDeviceLab rooms={[virtualRoom]} />);

    await screen.findByRole("option", { name: "Robot vacuum" });
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Virtual device type" }),
      "robot_vacuum",
    );
    await userEvent.type(screen.getByLabelText("Virtual device name"), "Test cleaner");
    await userEvent.click(screen.getByRole("button", { name: "Add virtual device" }));
    await waitFor(() => expect(api.createVirtualDevice).toHaveBeenCalled());
    expect(vi.mocked(api.createVirtualDevice).mock.calls[0]?.[0]).toEqual({
        template: "robot_vacuum",
        room_id: lounge.id,
        name: "Test cleaner",
    });
    await userEvent.click(screen.getByRole("button", { name: "Remove Test lamp" }));
    expect(window.confirm).toHaveBeenCalled();
    await waitFor(() => expect(api.deleteVirtualDevice).toHaveBeenCalled());
    expect(vi.mocked(api.deleteVirtualDevice).mock.calls[0]?.[0]).toBe("virtual-light");
  });

  it("exports and restores backups through their mutations", async () => {
    const createObjectUrl = vi.fn(() => "blob:backup");
    const revokeObjectUrl = vi.fn();
    Object.defineProperty(URL, "createObjectURL", { configurable: true, value: createObjectUrl });
    Object.defineProperty(URL, "revokeObjectURL", { configurable: true, value: revokeObjectUrl });
    vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => undefined);
    vi.spyOn(window, "confirm").mockReturnValue(true);
    wrap(<BackupControls canRestore />);

    await userEvent.click(screen.getByRole("button", { name: "Download backup" }));
    await waitFor(() => expect(api.exportBackup).toHaveBeenCalled());
    expect(createObjectUrl).toHaveBeenCalled();

    const file = new File(["{}"], "haven-backup.json", { type: "application/json" });
    await userEvent.upload(screen.getByLabelText("Choose backup file"), file);
    await waitFor(() => expect(api.restoreBackup).toHaveBeenCalledWith(file));
    expect(await screen.findByText("Restored 5 devices.")).toBeInTheDocument();
  });
  it("derives comfort language from live climate values", () => {
    expect(comfortLabel(cap("cold", "temperature", 17, "°C"))).toBe("Cool");
    expect(comfortLabel(cap("warm", "temperature", 26, "°C"))).toBe("Warm");
    expect(comfortLabel(cap("good", "temperature", 22, "°C"))).toBe(
      "Comfortable",
    );
  });
  it("builds typed automation actions", async () => {
    const close = vi.fn();
    wrap(<AutomationEditor data={data} onClose={close} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "create_notification",
    );
    await userEvent.clear(screen.getByRole("textbox", { name: "Action 1 message" }));
    await userEvent.type(
      screen.getByRole("textbox", { name: "Action 1 message" }),
      "Open the windows",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: expect.objectContaining({ type: "numeric_above" }),
          actions: [
            { type: "create_notification", title: null, message: "Open the windows", priority: null },
          ],
        }),
      ),
    );
    expect(close).toHaveBeenCalled();
  });
  it("builds strict automation reliability policies", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.clear(screen.getByLabelText("Trigger confirmation seconds"));
    await userEvent.type(screen.getByLabelText("Trigger confirmation seconds"), "120");
    await userEvent.clear(screen.getByLabelText("Trigger hysteresis"));
    await userEvent.type(screen.getByLabelText("Trigger hysteresis"), "1.5");
    await userEvent.selectOptions(screen.getByLabelText("Execution mode"), "restart");
    await userEvent.clear(screen.getByLabelText("Maximum runtime seconds"));
    await userEvent.type(screen.getByLabelText("Maximum runtime seconds"), "900");
    await userEvent.selectOptions(screen.getByLabelText("Retry attempts"), "2");
    await userEvent.clear(screen.getByLabelText("Retry delay seconds"));
    await userEvent.type(screen.getByLabelText("Retry delay seconds"), "15");
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          policy: {
            for_seconds: 120,
            hysteresis: 1.5,
            execution_mode: "restart",
            max_runtime_seconds: 900,
            retry_attempts: 2,
            retry_delay_seconds: 15,
          },
        }),
      ),
    );
  });
  it("builds durable wait-until actions", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "wait_until",
    );
    await userEvent.selectOptions(
      screen.getByLabelText("Action 1 condition capability"),
      "outside-temperature",
    );
    await userEvent.selectOptions(
      screen.getByLabelText("Action 1 condition operator"),
      "less_than",
    );
    await userEvent.clear(screen.getByLabelText("Action 1 condition value"));
    await userEvent.type(screen.getByLabelText("Action 1 condition value"), "18");
    await userEvent.clear(screen.getByLabelText("Action 1 timeout"));
    await userEvent.type(screen.getByLabelText("Action 1 timeout"), "600");
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          actions: [{
            type: "wait_until",
            condition: {
              type: "comparison",
              capability_id: "outside-temperature",
              operator: "less_than",
              value: 18,
            },
            timeout_seconds: 600,
          }],
        }),
      ),
    );
  });
  it("builds conditional scene branches", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "choose",
    );
    await userEvent.selectOptions(
      screen.getByLabelText("Action 1 condition capability"),
      "temperature",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          actions: [{
            type: "choose",
            condition: {
              type: "comparison",
              capability_id: "temperature",
              operator: "greater_than",
              value: 20,
            },
            then_actions: [{ type: "activate_scene", scene_id: "scene" }],
            else_actions: [],
          }],
        }),
      ),
    );
  });
  it("builds repeated device-event automation triggers", async () => {
    const close = vi.fn();
    wrap(<AutomationEditor data={data} onClose={close} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "event_received",
    );
    await userEvent.type(screen.getByLabelText("Event value"), "press");
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: {
            type: "event_received",
            capability_id: "doorbell-event",
            value: "press",
          },
        }),
      ),
    );
  });
  it("builds live capability comparison conditions", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Condition type" }),
      "capability_comparison",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Left comparison capability" }),
      "outside-temperature",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Condition operator" }),
      "less_than",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Right comparison capability" }),
      "temperature",
    );
    await userEvent.clear(screen.getByRole("spinbutton", { name: "Comparison margin" }));
    await userEvent.type(
      screen.getByRole("spinbutton", { name: "Comparison margin" }),
      "2",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          conditions: [
            {
              type: "capability_comparison",
              left_capability_id: "outside-temperature",
              operator: "less_than",
              right_capability_id: "temperature",
              margin: 2,
            },
          ],
        }),
      ),
    );
  });
  it("builds household-mode automation triggers", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "household_mode_changed",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger household mode" }),
      "night",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: { type: "household_mode_changed", mode: "night" },
        }),
      ),
    );
  });
  it("builds camera detection automation triggers", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "camera_event",
    );
    await screen.findByText("Balcony camera");
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger camera" }),
      protectCamera.id,
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Camera detection" }),
      "person",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: {
            type: "camera_event",
            camera_id: protectCamera.id,
            kind: "smart_detection",
            detection: "person",
          },
        }),
      ),
    );
  });
  it("builds Jellyfin playback automation triggers", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "media_playback",
    );
    await screen.findByText("Apple TV");
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Media player" }),
      "Apple TV",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Playback state" }),
      "playing",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: {
            type: "media_playback",
            device_name: "Apple TV",
            state: "playing",
          },
        }),
      ),
    );
  });
  it("builds camera-driven media control actions", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "camera_event",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "control_media",
    );
    await screen.findByRole("option", { name: "Apple TV" });
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 media player" }),
      "Apple TV",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 media command" }),
      "pause",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: expect.objectContaining({ type: "camera_event" }),
          actions: [{ type: "control_media", device_name: "Apple TV", command: "pause" }],
        }),
      ),
    );
  });
  it("builds sunset-aware media scenes with a restore point", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Condition type" }),
      "sun_below_horizon",
    );
    await userEvent.clear(screen.getByRole("spinbutton", { name: "Sunset offset" }));
    await userEvent.type(screen.getByRole("spinbutton", { name: "Sunset offset" }), "15");
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "activate_scene_with_restore",
    );
    await userEvent.clear(screen.getByRole("textbox", { name: "Action 1 restore key" }));
    await userEvent.type(screen.getByRole("textbox", { name: "Action 1 restore key" }), "media_lounge");
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          conditions: [{ type: "sun_below_horizon", offset_minutes: 15 }],
          actions: [{ type: "activate_scene_with_restore", scene_id: "scene", restore_key: "media_lounge" }],
        }),
      ),
    );
  });
  it("builds typed scene actions", async () => {
    wrap(<SceneEditor data={data} onClose={vi.fn()} />);
    await userEvent.clear(screen.getByLabelText("Scene name"));
    await userEvent.type(screen.getByLabelText("Scene name"), "Reading");
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Scene action 1 device" }),
      "switch",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Scene action 1 value" }),
      "on",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save scene" }));
    await waitFor(() =>
      expect(api.createScene).toHaveBeenCalledWith({
        name: "Reading",
        icon: "sparkles",
        actions: [
          {
            device_id: "light",
            capability_id: "switch",
            value: true,
          },
        ],
      }),
    );
  });
  it("renders native discoveries", async () => {
    vi.mocked(api.discoveredDevices).mockResolvedValueOnce([
      {
        address: "sensor-1",
        name: "Ruuvi sensor",
        protocol: "bthome_v2",
        last_seen: new Date().toISOString(),
        rssi: -62,
        scope: "room",
        observations: [
          { kind: "temperature", value: 21.4, unit: "°C" },
        ],
      },
    ]);
    wrap(<NativeDiscovery rooms={[lounge]} />);
    expect(await screen.findByText("Ruuvi sensor")).toBeInTheDocument();
    expect(screen.getByText(/21.4°C/)).toBeInTheDocument();
  });
  it("claims a discovered device into a selected room", async () => {
    const discovered = {
      address: "sensor-2",
      name: "BTHome sensor",
      protocol: "bthome_v2",
      manufacturer: "Acme Sensors",
      model: "Climate Mini",
      last_seen: new Date().toISOString(),
      rssi: null,
      scope: "room" as const,
      observations: [{ kind: "humidity", value: 48, unit: "%" }],
    };
    vi.mocked(api.claimDiscoveredDevice).mockResolvedValueOnce(light);
    wrap(<NativeDiscoveryModal device={discovered} rooms={[lounge]} onClaimed={vi.fn()} onClose={vi.fn()} />);
    expect(screen.getByText("Acme Sensors")).toBeInTheDocument();
    expect(screen.getByText("Climate Mini")).toBeInTheDocument();
    await userEvent.clear(screen.getByRole("textbox", { name: "Device name" }));
    await userEvent.type(screen.getByRole("textbox", { name: "Device name" }), "Bathroom humidity");
    await userEvent.click(screen.getByRole("button", { name: "Add to Haven" }));
    await waitFor(() => expect(api.claimDiscoveredDevice).toHaveBeenCalledWith({ address: "sensor-2", room_id: "r1", name: "Bathroom humidity" }));
  });
  it("claims a home-wide feed into Services without a room", async () => {
    vi.mocked(api.claimDiscoveredDevice).mockResolvedValueOnce(light);
    wrap(<NativeDiscoveryModal device={{ address: "github:repo", name: "Repository", protocol: "github", last_seen: new Date().toISOString(), rssi: null, scope: "home", observations: [{ kind: "connectivity", value: true }] }} rooms={[lounge]} onClaimed={vi.fn()} onClose={vi.fn()} />);

    expect(screen.getByText("Services · whole home")).toBeInTheDocument();
    expect(screen.queryByRole("combobox", { name: "Room" })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Add to Services" }));
    await waitFor(() => expect(api.claimDiscoveredDevice).toHaveBeenCalledWith({ address: "github:repo", room_id: null, name: "Repository" }));
  });
  it("opens setup from a discovered-device row", async () => {
    const onReview = vi.fn();
    wrap(<NativeDiscoveryDevice device={{ address: "sensor-3", name: "BLE sensor", protocol: "bthome_v2", last_seen: new Date().toISOString(), rssi: -58, scope: "room", observations: [{ kind: "temperature", value: 20.2, unit: "°C" }] }} onReview={onReview} />);
    await userEvent.click(screen.getByRole("button", { name: /BLE sensor/ }));
    expect(onReview).toHaveBeenCalledOnce();
  });
  it("renders scheduled routines", () => {
    wrap(
      <ScheduleList
        loading={false}
        schedules={[
          {
            id: "night",
            name: "Good Night",
            time: "22:30",
            scene: "Good Night",
            enabled: true,
            days: ["mon"],
          },
        ]}
      />,
    );
    expect(screen.getByText("22:30")).toBeInTheDocument();
    expect(screen.getByText("Activates Good Night")).toBeInTheDocument();
  });
  it("changes appearance preference", async () => {
    wrap(
      <ThemeProvider>
        <AppearancePicker />
      </ThemeProvider>,
    );
    await userEvent.click(screen.getByRole("button", { name: "Dark" }));
    expect(localStorage.getItem("haven-theme")).toBe("dark");
  });
  it("changes locale", async () => {
    wrap(<LocalePicker />);
    await userEvent.click(screen.getByRole("button", { name: "Deutsch" }));
    expect(localStorage.getItem("haven-locale")).toBe("de");
    await userEvent.click(screen.getByRole("button", { name: "English (UK)" }));
  });
  it("renders household context evidence", () => {
    wrap(
      <HouseholdContextCard
        loading={false}
        context={{
          mode: "away",
          occupied_rooms: [],
          people: [],
          evidence: "No room has reported presence for 15 minutes.",
          next_action: "Haven is watching for your return.",
          since: new Date().toISOString(),
          manual_until: null,
        }}
      />,
    );
    expect(screen.getByRole("heading", { name: "Away" })).toBeInTheDocument();
    expect(screen.getByText(/15 minutes/)).toBeInTheDocument();
  });
  it("renders trusted household presence from the context query", async () => {
    wrap(<HouseholdPresencePanel />);
    expect(await screen.findByText("Luna")).toBeInTheDocument();
    expect(screen.getByText("Luna's iPhone · Lounge AP")).toBeInTheDocument();
    expect(screen.getByText("Home")).toBeInTheDocument();
  });
  it("explains ActivityFeed decisions", () => {
    wrap(
      <ActivityFeed
        loading={false}
        entries={[
          {
            id: "activity",
            kind: "automation",
            title: "Bathroom fan ran automatically",
            reason: "Humidity rose above 70%.",
            outcome: "Haven turned on the fan.",
            created_at: new Date().toISOString(),
          },
        ]}
      />,
    );
    expect(screen.getByText(/Humidity rose above/)).toBeInTheDocument();
    expect(screen.getByText(/turned on the fan/)).toBeInTheDocument();
  });
  it("renders Metric", () => {
    wrap(<Metric icon={<span>i</span>} label="Inside" value="22°" />);
    expect(screen.getByText("Inside")).toBeInTheDocument();
  });
  it("renders Page", () => {
    wrap(
      <Page title="Title" sub="Subtitle">
        <p>Body</p>
      </Page>,
    );
    expect(screen.getByText("Body")).toBeInTheDocument();
  });
  it("navigates SectionTitle", async () => {
    wrap(<SectionTitle title="Rooms" action="All" actionTo="/rooms" />);
    expect(screen.getByRole("link", { name: /All/ })).toHaveAttribute(
      "href",
      "/rooms",
    );
  });
  it("renders RoomCard", () => {
    wrap(<RoomCard room={lounge} index={0} />);
    expect(screen.getByRole("link", { name: /Lounge/ })).toBeInTheDocument();
  });
  it("creates and assigns areas", async () => {
    wrap(<AreaManager home={data.home} />);
    await userEvent.type(screen.getByRole("textbox", { name: "New area name" }), "Upstairs");
    await userEvent.click(screen.getByRole("button", { name: /Add/ }));
    expect(api.createArea).toHaveBeenCalledWith({ name: "Upstairs" });
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Lounge area" }), "outside");
    expect(api.updateRoom).toHaveBeenCalledWith("r1", { name: "Lounge", area_id: "outside" });
  });
  it("sends natural-language home intents", async () => {
    wrap(<ConversationPanel />);
    await userEvent.type(screen.getByRole("textbox", { name: "Ask Haven" }), "What is the Lounge temperature?");
    await userEvent.click(screen.getByRole("button", { name: "Send message" }));
    await waitFor(() => expect(api.conversation).toHaveBeenCalledWith("What is the Lounge temperature?", expect.anything()));
    expect(await screen.findByRole("status")).toHaveTextContent("22.1°C");
  });
  it("creates local to-do items", async () => {
    wrap(<TodoPanel />);
    await userEvent.type(screen.getByRole("textbox", { name: "New to-do" }), "Buy filters");
    await userEvent.click(screen.getByRole("button", { name: /Add/ }));
    expect(api.createTodo).toHaveBeenCalledWith({ title: "Buy filters", completed: false, due: null });
  });
  it("creates local calendar events", async () => {
    wrap(<CalendarPanel />);
    await userEvent.type(screen.getByRole("textbox", { name: "Event title" }), "Boiler service");
    await userEvent.click(screen.getByRole("button", { name: /Add event/ }));
    await waitFor(() => expect(api.createCalendarEvent).toHaveBeenCalled());
  });
  it("keeps planner details available without crowding the Today view", async () => {
    wrap(<PlannerPage />);
    expect(screen.getByText("To-do")).toBeInTheDocument();
    expect(screen.getByText("Calendar")).toBeInTheDocument();
    expect(screen.queryByRole("textbox", { name: "Ask Haven" })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("tab", { name: /Weather & daylight/ }));
    expect(await screen.findByText("Next 48 hours")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("tab", { name: /Ask Haven/ }));
    expect(screen.getByRole("textbox", { name: "Ask Haven" })).toBeInTheDocument();
  });
  it("renders structured weather forecasts", async () => {
    wrap(<WeatherPanel />);
    expect(await screen.findAllByText("15.2°C")).toHaveLength(2);
    expect(api.weather).toHaveBeenCalledWith(48);
  });
  it("commands DeviceRow", async () => {
    wrap(<DeviceRow device={light} />);
    await userEvent.click(
      screen.getByRole("button", { name: "Turn on Floor Lamp switch" }),
    );
    expect(api.command).toHaveBeenCalled();
  });
  it("renders every writable DeviceRow capability", () => {
    wrap(<DeviceRow device={light} />);
    expect(screen.getByRole("button", { name: /Turn on Floor Lamp switch/ })).toBeInTheDocument();
    expect(screen.getByRole("slider", { name: "Floor Lamp brightness" })).toBeInTheDocument();
  });
  it("opens DeviceRow details without intercepting controls", async () => {
    const onOpen = vi.fn();
    wrap(<DeviceRow device={light} onOpen={onOpen} />);
    await userEvent.click(screen.getByRole("button", { name: "Open Floor Lamp details" }));
    expect(onOpen).toHaveBeenCalledOnce();
    await userEvent.click(screen.getByRole("button", { name: "Turn on Floor Lamp switch" }));
    expect(onOpen).toHaveBeenCalledOnce();
  });
  it("shows capability-driven device details", async () => {
    const onClose = vi.fn();
    const linkedScene = {
      ...data.scenes[0],
      actions: [{ device_id: light.id, capability_id: light.capabilities[0].id, value: true }],
    };
    wrap(<DeviceDetailModal device={light} locationName={lounge.name} automations={data.automations} scenes={[linkedScene]} onClose={onClose} />);
    const dialog = screen.getByRole("region", { name: "Floor Lamp" });
    expect(dialog).toHaveTextContent("Automated behaviour");
    expect(dialog).toHaveTextContent("Lamp rule");
    expect(dialog).toHaveTextContent("Movie Night");
    expect(dialog).toHaveTextContent("Lighting");
    expect(dialog).not.toHaveTextContent("Manual override");
    expect(await screen.findByText("Working normally")).toBeInTheDocument();
    expect(dialog).toHaveTextContent("Recent activity");
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
  it("controls cover positions through the backend", async () => {
    const blinds: Device = {
      id: "blinds",
      room_id: "r1",
      name: "Blinds",
      available: true,
      metadata,
      capabilities: [cap("position", "cover_position", 50, "%", true)],
    };
    wrap(
      <DeviceCapabilityControl
        device={blinds}
        capability={blinds.capabilities[0]}
      />,
    );
    fireEvent.change(screen.getByRole("slider", { name: "Blinds cover_position" }), {
      target: { value: "75" },
    });
    await waitFor(() =>
      expect(api.command).toHaveBeenLastCalledWith("blinds", "position", 75),
    );
  });
  it("sends Wake-on-LAN actions through the backend", async () => {
    const server: Device = {
      id: "storage-server",
      room_id: "r1",
      name: "Storage server",
      available: true,
      metadata: { ...metadata, protocol: "wake_on_lan", integration: "wake_on_lan" },
      capabilities: [cap("wake", "wake", "ready", undefined, true)],
    };
    wrap(
      <DeviceCapabilityControl
        device={server}
        capability={server.capabilities[0]}
      />,
    );
    await userEvent.click(screen.getByRole("button", { name: "Run Storage server wake" }));
    await waitFor(() =>
      expect(api.command).toHaveBeenLastCalledWith("storage-server", "wake", "press"),
    );
  });
  it("toggles boolean capabilities", async () => {
    const onChange = vi.fn();
    wrap(<CapabilityToggleControl capability={cap("power", "switch", false, undefined, true)} deviceName="Lamp" disabled={false} onChange={onChange} />);
    await userEvent.click(screen.getByRole("button", { name: "Turn on Lamp switch" }));
    expect(onChange).toHaveBeenCalledWith(true);
  });
  it("changes bounded numeric capabilities", () => {
    const onChange = vi.fn();
    const capability = cap("brightness", "brightness", 20, "%", true);
    wrap(<CapabilityRangeControl capability={capability} deviceName="Lamp" disabled={false} spec={{ min: 0, max: 100, step: 1 }} onChange={onChange} />);
    fireEvent.change(screen.getByRole("slider", { name: "Lamp brightness" }), { target: { value: "45" } });
    expect(onChange).toHaveBeenCalledWith(45);
  });
  it("submits unbounded numeric capabilities", async () => {
    const onChange = vi.fn();
    wrap(<CapabilityNumberControl capability={cap("power", "power", 10, "W", true)} deviceName="Plug" disabled={false} onChange={onChange} />);
    const input = screen.getByRole("spinbutton", { name: "Plug power" });
    await userEvent.clear(input);
    await userEvent.type(input, "25");
    await userEvent.click(screen.getByRole("button", { name: "Set" }));
    expect(onChange).toHaveBeenCalledWith(25);
  });
  it("changes select capabilities", async () => {
    const onChange = vi.fn();
    const capability = { ...cap("mode", "hvac_mode", "heat", undefined, true), options: ["heat", "cool"] };
    wrap(<CapabilitySelectControl capability={capability} deviceName="Thermostat" disabled={false} onChange={onChange} />);
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Thermostat hvac_mode" }), "cool");
    expect(onChange).toHaveBeenCalledWith("cool");
  });
  it("submits text and remote commands", async () => {
    const onChange = vi.fn();
    wrap(<CapabilityTextControl capability={cap("command", "remote_command", "", undefined, true)} deviceName="Remote" disabled={false} onChange={onChange} />);
    await userEvent.type(screen.getByRole("textbox", { name: "Remote remote_command" }), "play");
    await userEvent.click(screen.getByRole("button", { name: "Send" }));
    expect(onChange).toHaveBeenCalledWith("play");
  });
  it("runs command-only action capabilities", async () => {
    const onChange = vi.fn();
    wrap(<CapabilityActionControl capability={cap("chime", "button_event", "ready", undefined, true)} deviceName="Doorbell" disabled={false} onChange={onChange} />);
    await userEvent.click(screen.getByRole("button", { name: "Run Doorbell button_event" }));
    expect(onChange).toHaveBeenCalledWith("press");
  });
  it("renders MiniChart", async () => {
    wrap(<MiniChart capability={lounge.devices[0].capabilities[0]} points={[{
      capability_id: "temperature",
      timestamp: "2026-08-14T12:00:00Z",
      value: 22.1,
      recording_state: "recorded",
      missing_reason: null,
      recovered_change: null,
    }]} />);
    expect(screen.getByRole("img", { name: "temperature history" })).toBeInTheDocument();
  });
  it("renders SettingRow", () => {
    wrap(<SettingRow label="Database" value="Connected" good />);
    expect(screen.getByText("Connected")).toBeInTheDocument();
  });
  it("renders and opens a live network infrastructure card", async () => {
    const onOpen = vi.fn();
    wrap(<NetworkDeviceCard device={networkOverview.devices[0]} onOpen={onOpen} />);
    expect(screen.getByText("Cloud Gateway")).toBeInTheDocument();
    expect(screen.getByText("1d 1h")).toBeInTheDocument();
    expect(screen.getByLabelText(/Port 1, up, 1000 megabits per second/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Open Cloud Gateway details" }));
    expect(onOpen).toHaveBeenCalledOnce();
  });
  it("renders compact network ports and selects one", async () => {
    const onSelectPort = vi.fn();
    wrap(<NetworkPortGrid ports={networkOverview.devices[0].ports} onSelectPort={onSelectPort} />);
    expect(screen.getByText("1 active")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: /Port 1, up/ }));
    expect(onSelectPort).toHaveBeenCalledWith(networkOverview.devices[0].ports[0]);
  });
  it("shows network device and selected port details in a modal", async () => {
    const onClose = vi.fn();
    wrap(
      <NetworkDeviceModal
        device={networkOverview.devices[0]}
        initialSelectedPort={networkOverview.devices[0].ports[0]}
        clients={networkOverview.clients}
        onSelectClient={vi.fn()}
        onClose={onClose}
      />,
    );
    expect(screen.getByRole("heading", { name: "Cloud Gateway" })).toBeInTheDocument();
    expect(screen.getByLabelText("Port 1 details")).toHaveTextContent("Apple TV");
    expect(screen.getAllByRole("heading", { name: "Apple TV" })).toHaveLength(2);
    expect(screen.queryByRole("button", { name: "Refresh" })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
  it("sorts and selects clients through the network table", async () => {
    const onSelect = vi.fn();
    const secondClient = { ...networkOverview.clients[0], id: "second-client", name: "Zed TV" };
    wrap(<NetworkClientTable clients={[...networkOverview.clients, secondClient]} onSelect={onSelect} />);
    expect(screen.getByRole("heading", { name: "Apple TV" })).toBeInTheDocument();
    expect(screen.getAllByText(/Cloud Gateway/)).toHaveLength(2);
    await userEvent.click(screen.getByRole("button", { name: "Sort by Client" }));
    expect(screen.getAllByRole("heading")[0]).toHaveTextContent("Zed TV");
    await userEvent.click(screen.getByRole("row", { name: "Open Apple TV details" }));
    expect(onSelect).toHaveBeenCalledWith(networkOverview.clients[0]);
  });
  it("shows live network client details in a modal", async () => {
    const onClose = vi.fn();
    wrap(<NetworkClientModal client={networkOverview.clients[0]} onClose={onClose} />);
    expect(screen.getByRole("heading", { name: "Apple TV" }).closest("section")).toHaveTextContent("Connected now");
    expect(screen.getByRole("heading", { name: "Apple TV" }).closest("section")).toHaveTextContent("10.0.0.20");
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
  it("renders NotFoundPage", () => {
    wrap(<NotFoundPage />);
    expect(screen.getByText(/coming next/i)).toBeInTheDocument();
  });
});
