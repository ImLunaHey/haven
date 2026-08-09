import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ReactNode } from "react";
import App from "../App";
import Shell from "../Shell";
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
import AutomationToggle from "../components/AutomationToggle";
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
import Dashboard from "../pages/Dashboard";
import Rooms from "../pages/Rooms";
import RoomDetail from "../pages/RoomDetail";
import Devices from "../pages/Devices";
import AutomationsPage from "../pages/AutomationsPage";
import ScenesPage from "../pages/ScenesPage";
import EnergyPage from "../pages/EnergyPage";
import HistoryPage from "../pages/HistoryPage";
import SettingsPage from "../pages/SettingsPage";
import NotFoundPage from "../pages/NotFoundPage";
import LoginPage from "../pages/LoginPage";
import PlannerPage from "../pages/PlannerPage";
import NetworkPage from "../pages/NetworkPage";
import NetworkDeviceCard from "../components/NetworkDeviceCard";
import NetworkClientModal from "../components/NetworkClientModal";
import NetworkClientTable from "../components/NetworkClientTable";
import NetworkPortGrid from "../components/NetworkPortGrid";
import NetworkDeviceModal from "../components/NetworkDeviceModal";
import CameraCard from "../components/CameraCard";
import CameraDetailModal from "../components/CameraDetailModal";
import CameraRecordingControls from "../components/CameraRecordingControls";
import CameraLivePreview from "../components/CameraLivePreview";
import CameraEventTimeline from "../components/CameraEventTimeline";
import CameraEventModal from "../components/CameraEventModal";
import MediaActivityCard from "../components/MediaActivityCard";
import MediaSessionCard from "../components/MediaSessionCard";
import MediaAutomationSetup from "../components/MediaAutomationSetup";
import VirtualDeviceLab from "../components/VirtualDeviceLab";
import NotificationDeliverySettings from "../components/NotificationDeliverySettings";
import ZigbeeCommissioningPanel from "../components/ZigbeeCommissioningPanel";
import ZigbeeBackupControls from "../components/ZigbeeBackupControls";
import DeviceFirmwareUpdate from "../components/DeviceFirmwareUpdate";
import DeviceAutomationSuggestionsModal from "../components/DeviceAutomationSuggestionsModal";
import CamerasPage from "../pages/CamerasPage";
import MediaPage from "../pages/MediaPage";
import { api } from "../api";
import type { AppData } from "../appTypes";
import type { CameraDevice, CameraEvent, Capability, Device, EnergyOverview, MediaItem, MediaOverview, NetworkOverview, Room } from "../types";
import { comfortLabel } from "../domain";
vi.mock("../api", () => ({
  api: {
    authStatus: vi.fn(),
    login: vi.fn(),
    logout: vi.fn(),
    exportBackup: vi.fn(),
    restoreBackup: vi.fn(),
    health: vi.fn(),
    home: vi.fn(),
    deviceDetail: vi.fn(),
    certifications: vi.fn(),
    deviceCertification: vi.fn(),
    runDeviceCertification: vi.fn(),
    deviceAutomationSuggestions: vi.fn(),
    installDeviceAutomationSuggestion: vi.fn(),
    virtualDeviceTemplates: vi.fn(),
    createVirtualDevice: vi.fn(),
    deleteVirtualDevice: vi.fn(),
    energy: vi.fn(),
    network: vi.fn(),
    cameras: vi.fn(),
    protectDiagnostics: vi.fn(),
    updateCameraRecording: vi.fn(),
    cameraEvents: vi.fn(),
    media: vi.fn(),
    mediaLibrary: vi.fn(),
    mediaCommand: vi.fn(),
    mediaAutomationReadiness: vi.fn(),
    createMediaAutomationPreset: vi.fn(),
    integrationControllers: vi.fn(),
    integrationSettings: vi.fn(),
    updateIntegrationSettings: vi.fn(),
    zigbeeCommissioning: vi.fn(),
    startZigbeeCommissioning: vi.fn(),
    stopZigbeeCommissioning: vi.fn(),
    createZigbeeNetwork: vi.fn(),
    zigbeeBackupStatus: vi.fn(),
    exportZigbeeBackup: vi.fn(),
    restoreZigbeeNetwork: vi.fn(),
    zigbeeOtaStatus: vi.fn(),
    startZigbeeOta: vi.fn(),
    cancelZigbeeOta: vi.fn(),
    createArea: vi.fn(),
    updateArea: vi.fn(),
    deleteArea: vi.fn(),
    updateRoom: vi.fn(),
    calendar: vi.fn(),
    createCalendarEvent: vi.fn(),
    updateCalendarEvent: vi.fn(),
    deleteCalendarEvent: vi.fn(),
    todos: vi.fn(),
    createTodo: vi.fn(),
    updateTodo: vi.fn(),
    deleteTodo: vi.fn(),
    conversation: vi.fn(),
    weather: vi.fn(),
    scenes: vi.fn(),
    automations: vi.fn(),
    automationPacks: vi.fn(),
    installAutomationPack: vi.fn(),
    schedules: vi.fn(),
    discoveredDevices: vi.fn(),
    claimDiscoveredDevice: vi.fn(),
    history: vi.fn(),
    command: vi.fn(),
    activateScene: vi.fn(),
    createScene: vi.fn(),
    updateScene: vi.fn(),
    deleteScene: vi.fn(),
    runAutomation: vi.fn(),
    createAutomation: vi.fn(),
    updateAutomation: vi.fn(),
    deleteAutomation: vi.fn(),
    runs: vi.fn(),
    notifications: vi.fn(),
    notificationDeliverySettings: vi.fn(),
    updateNotificationDeliverySettings: vi.fn(),
    testNotificationDelivery: vi.fn(),
    activity: vi.fn(),
    context: vi.fn(),
    setMode: vi.fn(),
    readNotification: vi.fn(),
  },
}));
const cap = (
  id: string,
  kind: Capability["kind"],
  value: number | boolean | string,
  unit?: string,
  writable = false,
): Capability => ({
  id,
  kind,
  name: kind,
  writable,
  unit: unit ?? null,
  value,
  state_class: null,
  options: [],
});
const metadata = {
  protocol: null,
  integration: null,
  address: null,
  manufacturer: null,
  model: null,
  last_seen: null,
  energy_role: null,
};
const light: Device = {
  id: "light",
  room_id: "r1",
  name: "Floor Lamp",
  available: true,
  metadata,
  capabilities: [
    cap("switch", "switch", false, undefined, true),
    cap("bright", "brightness", 0, "%", true),
  ],
};
const lounge: Room = {
  id: "r1",
  area_id: "inside",
  name: "Lounge",
  devices: [
    {
      id: "temp",
      room_id: "r1",
      name: "Temperature",
      available: true,
      metadata,
      capabilities: [cap("temperature", "temperature", 22.1, "°C")],
    },
    {
      id: "humidity",
      room_id: "r1",
      name: "Humidity",
      available: true,
      metadata,
      capabilities: [cap("humidity", "humidity", 46, "%")],
    },
    light,
    {
      id: "doorbell",
      room_id: "r1",
      name: "Doorbell",
      available: true,
      metadata,
      capabilities: [cap("doorbell-event", "button_event", "idle")],
    },
    {
      id: "climate",
      room_id: "r1",
      name: "Climate",
      available: true,
      metadata,
      capabilities: [cap("target", "target_temperature", 21, "°C", true)],
    },
    {
      id: "energy",
      room_id: "r1",
      name: "Energy Monitor",
      available: true,
      metadata,
      capabilities: [
        cap("power", "power", 1.8, "kW"),
        cap("energy", "energy", 4.8, "kWh"),
      ],
    },
  ],
};
const outside: Room = {
  id: "out",
  area_id: "outside",
  name: "Outside",
  devices: [
    {
      id: "outside-temp",
      room_id: "out",
      name: "Temperature",
      available: true,
      metadata,
      capabilities: [cap("outside-temperature", "temperature", 15, "°C")],
    },
  ],
};
const data: AppData = {
  home: {
    id: "home",
    name: "My Home",
    areas: [
      { id: "inside", name: "Apartment" },
      { id: "outside", name: "Exterior" },
    ],
    rooms: [lounge, outside],
  },
  scenes: [{ id: "scene", name: "Movie Night", icon: "film", actions: [] }],
  automations: [
    {
      id: "automation",
      name: "Lamp rule",
      enabled: true,
      trigger: {
        type: "numeric_above",
        capability_id: "temperature",
        value: 24,
      },
      conditions: [],
      actions: [
        {
          type: "set_capability",
          device_id: "light",
          capability_id: "switch",
          value: true,
        },
      ],
      cooldown_seconds: 300,
      policy: {
        for_seconds: 0,
        hysteresis: 0,
        execution_mode: "single",
        max_runtime_seconds: 300,
        retry_attempts: 0,
        retry_delay_seconds: 5,
      },
      last_run: null,
    },
  ],
};
const energyOverview: EnergyOverview = {
  generated_at: new Date().toISOString(),
  home_consumption_w: 204,
  solar_generation_w: 1420,
  grid_import_w: 0,
  grid_export_w: 806,
  battery_power_w: -410,
  battery_charge_percent: 68,
  energy_today_kwh: 4.82,
  self_sufficiency_percent: 100,
  sources: [],
  devices: [{ id: "rack", name: "Network Rack", power_w: 72, energy_today_kwh: 1.2, share_percent: 35.3 }],
  rooms: [{ id: "r1", name: "Lounge", power_w: 204, energy_today_kwh: 4.82, share_percent: 100 }],
};
const networkOverview: NetworkOverview = {
  generated_at: new Date().toISOString(),
  status: "connected",
  total_poe_power_w: 15.4,
  download_bps: 12_000,
  upload_bps: 4_000,
  devices: [
    {
      id: "gateway",
      name: "Cloud Gateway",
      model: "UDM",
      kind: "gateway",
      ip_address: "10.0.0.1",
      online: true,
      firmware: "5.1.0",
      uptime_seconds: 90_000,
      client_count: 4,
      poe_power_w: 0,
      download_bps: 8_000,
      upload_bps: 2_000,
      ports: [
        {
          index: 1,
          name: "Living room media",
          up: true,
          speed_mbps: 1_000,
          poe_power_w: 7.2,
          poe_enabled: true,
          client_name: "Apple TV",
        },
        {
          index: 2,
          name: "Port 2",
          up: false,
          speed_mbps: null,
          poe_power_w: null,
          poe_enabled: false,
          client_name: null,
        },
      ],
    },
  ],
  clients: [
    {
      id: "client",
      name: "Apple TV",
      vendor: "Apple",
      ip_address: "10.0.0.20",
      connection: "wired",
      network: "Default",
      connected_to: "Cloud Gateway",
      connected_to_id: "gateway",
      signal_dbm: null,
      uptime_seconds: 3_600,
      download_bps: 4_000,
      upload_bps: 2_000,
    },
  ],
};
const protectCamera: CameraDevice = {
  id: "protect-camera",
  name: "Balcony camera",
  model: "G5 Flex",
  integration: "unifi_protect",
  online: true,
  recording: false,
  recording_mode: "never",
  motion_detection: false,
  firmware: "5.3.95",
  ip_address: "10.0.0.103",
  network_client_id: "camera-client",
  connected_to: "Lounge Switch",
  connected_to_id: "switch",
  poe_power_w: 4.2,
  has_smart_detect: true,
  has_package_camera: false,
  has_speaker: false,
  microphone_enabled: true,
  last_seen: new Date().toISOString(),
  channels: [{ id: 0, name: "High", width: 2688, height: 1512, fps: 30 }],
};
const genericCamera: CameraDevice = {
  ...protectCamera,
  id: "generic:hallway",
  name: "Hallway camera",
  model: "Generic HTTP camera",
  integration: "generic_camera",
  recording: false,
  has_smart_detect: false,
  connected_to: "Direct local HTTP",
  poe_power_w: null,
};
const protectEvent: CameraEvent = {
  id: "protect-event",
  camera_id: protectCamera.id,
  camera_name: protectCamera.name,
  kind: "smart_detection",
  detections: ["person"],
  score: 92,
  started_at: new Date().toISOString(),
  ended_at: new Date().toISOString(),
  has_thumbnail: true,
  has_clip: true,
  source_type: "smartDetectZone",
};
const mediaOverview: MediaOverview = {
  status: "connected",
  server_name: "nova",
  version: "10.11.6",
  updated_at: new Date().toISOString(),
  sessions: [{
    id: "media-session",
    user_name: "Luna",
    device_name: "Apple TV",
    client: "Jellyfin tvOS",
    state: "playing",
    item_id: "movie",
    title: "Arrival",
    series_name: null,
    season_name: null,
    media_type: "Movie",
    position_seconds: 300,
    duration_seconds: 6_000,
    last_activity: new Date().toISOString(),
    supports_remote_control: true,
  }],
};
const mediaLibrary: MediaItem[] = [{
  id: "movie",
  name: "Arrival",
  media_type: "Movie",
  series_name: null,
  season_name: null,
  production_year: 2016,
  duration_seconds: 6_960,
  community_rating: 7.9,
  has_image: true,
}];
const wrap = (ui: ReactNode, path = "/") =>
  render(
    <QueryClientProvider
      client={
        new QueryClient({ defaultOptions: { queries: { retry: false } } })
      }
    >
      <MemoryRouter initialEntries={[path]}>{ui}</MemoryRouter>
    </QueryClientProvider>,
  );
beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(api.authStatus).mockResolvedValue({
    enabled: false,
    authenticated: true,
    user: null,
  });
  vi.mocked(api.login).mockResolvedValue({
    enabled: true,
    authenticated: true,
    user: { username: "luna", name: "Luna Williams", role: "owner" },
  });
  vi.mocked(api.logout).mockResolvedValue();
  vi.mocked(api.exportBackup).mockResolvedValue(new Blob(["{}"], { type: "application/json" }));
  vi.mocked(api.restoreBackup).mockResolvedValue({
    restored_at: new Date().toISOString(),
    rooms: 1,
    devices: 5,
    automations: 1,
    scenes: 1,
    history_points: 24,
  });
  vi.mocked(api.health).mockResolvedValue({
    status: "ok",
    database: "connected",
    uptime_seconds: 60,
    integrations: { brrr: "disabled" },
  });
  vi.mocked(api.home).mockResolvedValue(data.home);
  vi.mocked(api.deviceDetail).mockResolvedValue({
    device: light,
    room_name: lounge.name,
    diagnostics: [{ code: "healthy", severity: "info", label: "Working normally", detail: "No device issues are currently detected." }],
    events: [{ id: "event-1", device_id: light.id, event_type: "device_state_changed", capability_id: "switch", capability_name: "Switch", value: false, source: "virtual", timestamp: new Date().toISOString() }],
    automation_ids: ["automation"],
    scene_ids: ["scene"],
  });
  vi.mocked(api.certifications).mockResolvedValue([]);
  vi.mocked(api.deviceCertification).mockRejectedValue(new Error("Not checked"));
  vi.mocked(api.runDeviceCertification).mockRejectedValue(new Error("Not checked"));
  vi.mocked(api.deviceAutomationSuggestions).mockResolvedValue([
    {
      key: "occupancy_lights",
      title: "Turn lights off automatically",
      description: "After the room is empty for five minutes, turn off its lights and lamps.",
      automation_count: 1,
    },
  ]);
  vi.mocked(api.installDeviceAutomationSuggestion).mockResolvedValue([]);
  vi.mocked(api.virtualDeviceTemplates).mockResolvedValue([
    { id: "light", name: "Light", description: "Dimmable light" },
    { id: "robot_vacuum", name: "Robot vacuum", description: "Cleaning controls" },
  ]);
  vi.mocked(api.createVirtualDevice).mockResolvedValue(light);
  vi.mocked(api.deleteVirtualDevice).mockResolvedValue();
  vi.mocked(api.energy).mockResolvedValue(energyOverview);
  vi.mocked(api.network).mockResolvedValue(networkOverview);
  vi.mocked(api.cameras).mockResolvedValue([protectCamera]);
  vi.mocked(api.protectDiagnostics).mockResolvedValue({ enabled: true, status: "connected", camera_count: 1, online_camera_count: 1, live_view_available: true, event_timeline_available: true, management_access: "allowed", detail: "All local camera access is available." });
  vi.mocked(api.updateCameraRecording).mockResolvedValue();
  vi.mocked(api.cameraEvents).mockResolvedValue([protectEvent]);
  vi.mocked(api.media).mockResolvedValue(mediaOverview);
  vi.mocked(api.mediaLibrary).mockResolvedValue(mediaLibrary);
  vi.mocked(api.mediaCommand).mockResolvedValue();
  vi.mocked(api.mediaAutomationReadiness).mockResolvedValue({ location_configured: true, scenes_available: true, players_available: true, cameras_available: true });
  vi.mocked(api.createMediaAutomationPreset).mockResolvedValue([]);
  vi.mocked(api.integrationControllers).mockResolvedValue([
    { id: "zigbee", name: "Native Zigbee", enabled: false, status: "disabled", detail: "Enable after connecting a coordinator." },
    { id: "matter", name: "Matter controller", enabled: false, status: "disabled", detail: "Enable after a fabric is available." },
    { id: "bluetooth", name: "Bluetooth / BTHome", enabled: true, status: "connected", detail: "Direct local advertisements." },
  ]);
  vi.mocked(api.integrationSettings).mockResolvedValue({
    config_writable: true,
    bluetooth: { enabled: true, adapter: "auto", active_scan: false, encrypted_device_count: 0, gatt_device_count: 0 },
    zigbee: { enabled: false, transport: "tcp://zigbee.local:6638", channel: 15 },
    matter: { enabled: false, production_attestation: false, allow_test_roots: false, paa_roots: "", cd_roots: "", paa_roots_configured: false, cd_roots_configured: false, thread_credentials_configured: false, wifi_credentials_configured: false },
    homekit: { enabled: false, pairing_storage: "data/homekit/controller.json" },
    zwave: { enabled: false, serial_port: "/dev/ttyACM0", driver_script: "../zwave-driver/driver.mjs", cache_dir: "data/zwave/cache", security_keys_configured: false },
  });
  vi.mocked(api.zigbeeCommissioning).mockResolvedValue({
    enabled: true,
    state: "ready",
    transport: "tcp://zigbee.local:6638",
    channel: 15,
    session_id: null,
    permit_join_until: null,
    discovered_devices: 0,
    detail: "Coordinator connected. Pairing is closed.",
  });
  vi.mocked(api.startZigbeeCommissioning).mockResolvedValue({
    enabled: true,
    state: "commissioning",
    transport: "tcp://zigbee.local:6638",
    channel: 15,
    session_id: "pairing-session",
    permit_join_until: new Date(Date.now() + 180_000).toISOString(),
    discovered_devices: 0,
    detail: "Pairing is open.",
  });
  vi.mocked(api.stopZigbeeCommissioning).mockResolvedValue({
    enabled: true,
    state: "ready",
    transport: "tcp://zigbee.local:6638",
    channel: 15,
    session_id: null,
    permit_join_until: null,
    discovered_devices: 0,
    detail: "Coordinator connected. Pairing is closed.",
  });
  vi.mocked(api.createZigbeeNetwork).mockResolvedValue({
    enabled: true,
    state: "connecting",
    transport: "tcp://zigbee.local:6638",
    channel: 15,
    session_id: null,
    permit_join_until: null,
    discovered_devices: 0,
    detail: "Creating a new encrypted Zigbee network…",
  });
  vi.mocked(api.zigbeeBackupStatus).mockResolvedValue({
    available: true,
    created_at: "2026-08-09T12:00:00Z",
    network_fingerprint: "A1B2C3D4E5F6",
  });
  vi.mocked(api.exportZigbeeBackup).mockResolvedValue(new Blob(["{}"], { type: "application/json" }));
  vi.mocked(api.restoreZigbeeNetwork).mockResolvedValue({
    enabled: true,
    state: "connecting",
    transport: "tcp://zigbee.local:6638",
    channel: 15,
    session_id: null,
    permit_join_until: null,
    discovered_devices: 0,
    detail: "Restoring the encrypted Zigbee network…",
  });
  vi.mocked(api.zigbeeOtaStatus).mockResolvedValue({
    state: "idle",
    description: null,
    manufacturer_code: null,
    image_type: null,
    file_version: null,
    bytes_total: null,
    progress_percent: null,
    detail: "No firmware update is active.",
    updated_at: "2026-08-09T12:00:00Z",
  });
  vi.mocked(api.startZigbeeOta).mockResolvedValue({
    state: "offered",
    description: "Test image",
    manufacturer_code: 4660,
    image_type: 1,
    file_version: 16909060,
    bytes_total: 1024,
    progress_percent: null,
    detail: "The validated image is offered locally.",
    updated_at: "2026-08-09T12:01:00Z",
  });
  vi.mocked(api.cancelZigbeeOta).mockResolvedValue({
    state: "cancelled",
    description: "Test image",
    manufacturer_code: 4660,
    image_type: 1,
    file_version: 16909060,
    bytes_total: 1024,
    progress_percent: null,
    detail: "Firmware update cancelled by the owner.",
    updated_at: "2026-08-09T12:02:00Z",
  });
  vi.mocked(api.createArea).mockResolvedValue({ id: "new", name: "Upstairs" });
  vi.mocked(api.updateArea).mockResolvedValue(data.home.areas[0]);
  vi.mocked(api.deleteArea).mockResolvedValue();
  vi.mocked(api.updateRoom).mockResolvedValue(lounge);
  vi.mocked(api.calendar).mockResolvedValue([]);
  vi.mocked(api.createCalendarEvent).mockImplementation(async (input) => ({ id: "event", ...input }));
  vi.mocked(api.updateCalendarEvent).mockImplementation(async (id, input) => ({ id, ...input }));
  vi.mocked(api.deleteCalendarEvent).mockResolvedValue();
  vi.mocked(api.todos).mockResolvedValue([]);
  vi.mocked(api.createTodo).mockImplementation(async (input) => ({ id: "todo", ...input }));
  vi.mocked(api.updateTodo).mockImplementation(async (id, input) => ({ id, ...input }));
  vi.mocked(api.deleteTodo).mockResolvedValue();
  vi.mocked(api.conversation).mockResolvedValue({ speech: "Lounge is 22.1°C.", action: "state_queried" });
  vi.mocked(api.weather).mockResolvedValue({
    generated_at: new Date().toISOString(),
    unit: "°C",
    points: [{ timestamp: new Date().toISOString(), condition: "partly_cloudy", temperature: 15.2, temperature_low: 12.8, precipitation_probability: 20, wind_speed: 9, wind_bearing: 215 }],
  });
  vi.mocked(api.scenes).mockResolvedValue(data.scenes);
  vi.mocked(api.automations).mockResolvedValue(data.automations);
  vi.mocked(api.automationPacks).mockResolvedValue([]);
  vi.mocked(api.installAutomationPack).mockResolvedValue([]);
  vi.mocked(api.schedules).mockResolvedValue([]);
  vi.mocked(api.discoveredDevices).mockResolvedValue([]);
  vi.mocked(api.claimDiscoveredDevice).mockResolvedValue(light);
  vi.mocked(api.history).mockResolvedValue([
    {
      capability_id: "temperature",
      timestamp: new Date().toISOString(),
      value: 22.1,
    },
  ]);
  vi.mocked(api.notifications).mockResolvedValue([]);
  vi.mocked(api.notificationDeliverySettings).mockResolvedValue({ config_writable: true, enabled: true, webhook_configured: true, title: "Haven", sound: "default", interruption_level: "active", quiet_hours_interruption_level: "passive", critical_volume: 1, max_attempts: 3, retry_seconds: 2, expiration_minutes: 15 });
  vi.mocked(api.updateNotificationDeliverySettings).mockImplementation(async (input) => ({ config_writable: true, enabled: input.enabled, webhook_configured: !input.clear_webhook, title: input.title, sound: input.sound, interruption_level: input.interruption_level, quiet_hours_interruption_level: input.quiet_hours_interruption_level, critical_volume: input.critical_volume, max_attempts: input.max_attempts, retry_seconds: input.retry_seconds, expiration_minutes: input.expiration_minutes }));
  vi.mocked(api.testNotificationDelivery).mockResolvedValue();
  vi.mocked(api.activity).mockResolvedValue([
    {
      id: "activity",
      kind: "automation",
      title: "Bathroom fan ran automatically",
      reason: "Humidity rose above 70%.",
      outcome: "Haven turned on the fan.",
      created_at: new Date().toISOString(),
    },
  ]);
  vi.mocked(api.context).mockResolvedValue({
    mode: "home",
    occupied_rooms: ["Lounge"],
    people: [
      {
        id: "luna",
        name: "Luna",
        state: "home",
        source: "Luna's iPhone · Lounge AP",
      },
    ],
    evidence: "Luna at home, with presence active in Lounge.",
    next_action: "Haven will adapt as presence moves between rooms.",
    since: new Date().toISOString(),
    manual_until: null,
  });
  vi.mocked(api.runs).mockResolvedValue([]);
  vi.mocked(api.command).mockResolvedValue({});
  vi.mocked(api.createAutomation).mockResolvedValue(data.automations[0]);
  vi.mocked(api.updateAutomation).mockResolvedValue(data.automations[0]);
  vi.mocked(api.createScene).mockResolvedValue(data.scenes[0]);
  vi.mocked(api.updateScene).mockResolvedValue(data.scenes[0]);
  vi.mocked(api.deleteScene).mockResolvedValue();
  globalThis.fetch = vi
    .fn()
    .mockResolvedValue({
      ok: true,
      json: () =>
        Promise.resolve({
          status: "ok",
          database: "connected",
          uptime_seconds: 60,
          integrations: { brrr: "disabled" },
        }),
    }) as typeof fetch;
});
afterEach(cleanup);
describe("shared components", () => {
  it("sends a configured external notification test", async () => {
    wrap(<NotificationDeliverySettings />);
    expect(await screen.findByText("Connected")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Send test" }));
    await waitFor(() => expect(api.testNotificationDelivery).toHaveBeenCalled());
    expect(await screen.findByText("Test sent")).toBeInTheDocument();
  });

  it("saves brrr settings without returning the existing webhook key", async () => {
    wrap(<NotificationDeliverySettings />);
    await screen.findByText("Connected");
    await userEvent.clear(screen.getByLabelText("Notification title"));
    await userEvent.type(screen.getByLabelText("Notification title"), "Apartment");
    await userEvent.click(screen.getByRole("button", { name: "Save delivery" }));
    await waitFor(() => expect(api.updateNotificationDeliverySettings).toHaveBeenCalledWith(expect.objectContaining({ title: "Apartment", webhook_key: null, clear_webhook: false })));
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
            { type: "create_notification", message: "Open the windows" },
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
      observations: [{ kind: "humidity", value: 48, unit: "%" }],
    };
    const onClaim = vi.fn();
    wrap(<NativeDiscoveryModal device={discovered} rooms={[lounge]} pending={false} error={false} onClaim={onClaim} onClose={vi.fn()} />);
    expect(screen.getByText("Acme Sensors")).toBeInTheDocument();
    expect(screen.getByText("Climate Mini")).toBeInTheDocument();
    await userEvent.clear(screen.getByRole("textbox", { name: "Device name" }));
    await userEvent.type(screen.getByRole("textbox", { name: "Device name" }), "Bathroom humidity");
    await userEvent.click(screen.getByRole("button", { name: "Add to Haven" }));
    expect(onClaim).toHaveBeenCalledWith({ address: "sensor-2", room_id: "r1", name: "Bathroom humidity" });
  });
  it("opens setup from a discovered-device row", async () => {
    const onReview = vi.fn();
    wrap(<NativeDiscoveryDevice device={{ address: "sensor-3", name: "BLE sensor", protocol: "bthome_v2", last_seen: new Date().toISOString(), rssi: -58, observations: [{ kind: "temperature", value: 20.2, unit: "°C" }] }} onReview={onReview} />);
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
  it("renders the planner page", () => {
    wrap(<PlannerPage />);
    expect(screen.getByText("Ask Haven")).toBeInTheDocument();
    expect(screen.getByText("To-do")).toBeInTheDocument();
    expect(screen.getByText("Calendar")).toBeInTheDocument();
  });
  it("renders structured weather forecasts", async () => {
    wrap(<WeatherPanel />);
    expect(await screen.findByText("15.2°C")).toBeInTheDocument();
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
    wrap(<DeviceDetailModal device={light} room={lounge} automations={data.automations} scenes={[linkedScene]} onClose={onClose} />);
    const dialog = screen.getByRole("dialog", { name: "Floor Lamp" });
    expect(dialog).toHaveTextContent("Automated behaviour");
    expect(dialog).toHaveTextContent("Lamp rule");
    expect(dialog).toHaveTextContent("Movie Night");
    expect(dialog).toHaveTextContent("Manual override");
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
    wrap(<MiniChart capability={lounge.devices[0].capabilities[0]} />);
    await waitFor(() => expect(api.history).toHaveBeenCalled());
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
        selectedPort={networkOverview.devices[0].ports[0]}
        clients={networkOverview.clients}
        onSelectPort={vi.fn()}
        onSelectClient={vi.fn()}
        onClose={onClose}
      />,
    );
    expect(screen.getByRole("dialog", { name: "Cloud Gateway" })).toBeInTheDocument();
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
    await userEvent.click(screen.getByRole("button", { name: "Client" }));
    expect(screen.getAllByRole("heading")[0]).toHaveTextContent("Zed TV");
    await userEvent.click(screen.getByRole("row", { name: "Open Apple TV details" }));
    expect(onSelect).toHaveBeenCalledWith(networkOverview.clients[0]);
  });
  it("shows live network client details in a modal", async () => {
    const onClose = vi.fn();
    wrap(<NetworkClientModal client={networkOverview.clients[0]} onClose={onClose} />);
    expect(screen.getByRole("dialog", { name: "Apple TV" })).toHaveTextContent("Connected now");
    expect(screen.getByRole("dialog", { name: "Apple TV" })).toHaveTextContent("10.0.0.20");
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
  it("renders NotFoundPage", () => {
    wrap(<NotFoundPage />);
    expect(screen.getByText(/coming next/i)).toBeInTheDocument();
  });
});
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
    expect(screen.getByRole("heading", { name: "Arrival" })).toBeInTheDocument();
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
    expect(screen.getAllByText("—").length).toBeGreaterThan(0);
    expect(screen.getByText("Lounge")).toBeInTheDocument();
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
    await userEvent.click(screen.getByRole("button", { name: "+" }));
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
    expect(dialog).toHaveTextContent("Snapshot");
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
    await userEvent.click(screen.getByRole("button", { name: "7D" }));
    await waitFor(() =>
      expect(api.history).toHaveBeenCalledWith("temperature", "7d"),
    );
  });
  it("renders SettingsPage health", async () => {
    wrap(<SettingsPage connected rooms={[lounge]} />);
    expect(await screen.findByText("Operational")).toBeInTheDocument();
  });
});
describe("application components", () => {
  it("shows LoginPage before requesting protected home data", async () => {
    vi.mocked(api.authStatus).mockResolvedValueOnce({
      enabled: true,
      authenticated: false,
      user: null,
    });
    wrap(<Shell />);
    expect(await screen.findByRole("heading", { name: "Welcome home" })).toBeInTheDocument();
    expect(api.home).not.toHaveBeenCalled();
  });
  it("renders Shell from query data", async () => {
    wrap(<Shell />);
    expect(await screen.findByText(/Good (morning|afternoon|evening)/)).toBeInTheDocument();
  });
  it("renders App", async () => {
    render(<App />);
    expect(await screen.findByText(/Good (morning|afternoon|evening)/)).toBeInTheDocument();
  });
});
