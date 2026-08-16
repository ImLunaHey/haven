import { cleanup, render } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { DialogManagerProvider } from "@lucid-softworks/dialog-manager";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, vi } from "vitest";
import type { ReactNode } from "react";
import { api } from "../api";
import { authClient } from "../authClient";
import type { AppData } from "../appTypes";
import type { CameraDevice, CameraEvent, Capability, Device, EnergyForecast, EnergyMeterDetail, EnergyOverview, EnergyTariff, EnergyTariffSettings, MediaItem, MediaOverview, NetworkOverview, NotificationDestinations, Room } from "../types";
import "../i18n";
vi.mock("../authClient", () => ({
  authClient: {
    useSession: vi.fn(),
    signIn: { username: vi.fn(), anonymous: vi.fn(), passkey: vi.fn() },
    changePassword: vi.fn(),
    listSessions: vi.fn(),
    revokeSession: vi.fn(),
    revokeOtherSessions: vi.fn(),
    revokeSessions: vi.fn(),
    twoFactor: { generateBackupCodes: vi.fn(), verifyBackupCode: vi.fn() },
    passkey: { addPasskey: vi.fn(), deletePasskey: vi.fn(), updatePasskey: vi.fn(), listUserPasskeys: vi.fn() },
    admin: {
      listUsers: vi.fn(),
      createUser: vi.fn(),
      setUserPassword: vi.fn(),
      removeUser: vi.fn(),
      setRole: vi.fn(),
      banUser: vi.fn(),
      unbanUser: vi.fn(),
      impersonateUser: vi.fn(),
      stopImpersonating: vi.fn(),
      listUserSessions: vi.fn(),
      revokeUserSession: vi.fn(),
    },
    useListPasskeys: vi.fn(),
    signOut: vi.fn(),
  },
}));
vi.mock("../api", () => ({
  api: {
    exportBackup: vi.fn(),
    restoreBackup: vi.fn(),
    guestGrants: vi.fn(),
    issueGuestGrant: vi.fn(),
    revokeGuestGrant: vi.fn(),
    auditEvents: vi.fn(),
    health: vi.fn(),
    home: vi.fn(),
    deviceDetail: vi.fn(),
    updateDevice: vi.fn(),
    updateDeviceControlPolicy: vi.fn(),
    certifications: vi.fn(),
    deviceCertification: vi.fn(),
    runDeviceCertification: vi.fn(),
    deviceAutomationSuggestions: vi.fn(),
    installDeviceAutomationSuggestion: vi.fn(),
    virtualDeviceTemplates: vi.fn(),
    createVirtualDevice: vi.fn(),
    deleteVirtualDevice: vi.fn(),
    energy: vi.fn(),
    energyMeterTopology: vi.fn(),
    energyMeterDetail: vi.fn(),
    updateEnergyMeterTopology: vi.fn(),
    setupEnergyMeter: vi.fn(),
    energyForecast: vi.fn(),
    energyTariffSettings: vi.fn(),
    energyTariff: vi.fn(),
    energyTariffProviders: vi.fn(),
    updateEnergyTariffSettings: vi.fn(),
    network: vi.fn(),
    cameras: vi.fn(),
    protectDiagnostics: vi.fn(),
    updateCameraRecording: vi.fn(),
    cameraEvents: vi.fn(),
    media: vi.fn(),
    mediaLibrary: vi.fn(),
    dlnaServers: vi.fn(),
    dlnaBrowse: vi.fn(),
    playDlnaResource: vi.fn(),
    radioStations: vi.fn(),
    radioFacets: vi.fn(),
    radioPlayback: vi.fn(),
    googleTts: vi.fn(),
    synthesizeSpeech: vi.fn(),
    mediaCommand: vi.fn(),
    mediaAutomationReadiness: vi.fn(),
    createMediaAutomationPreset: vi.fn(),
    integrationControllers: vi.fn(),
    psnOverview: vi.fn(),
    integrationSettings: vi.fn(),
    appleTvController: vi.fn(),
    startAppleTvPairing: vi.fn(),
    finishAppleTvPairing: vi.fn(),
    forgetAppleTv: vi.fn(),
    updateIntegrationSettings: vi.fn(),
    startYaleXsAuthorization: vi.fn(),
    startNetatmoAuthorization: vi.fn(),
    registerHueBridge: vi.fn(),
    discoverHueBridges: vi.fn(),
    discoverShellyDevices: vi.fn(),
    discoverTpLinkDevices: vi.fn(),
    discoverOnvifCameras: vi.fn(),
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
    sun: vi.fn(),
    scenes: vi.fn(),
    automations: vi.fn(),
    automationPacks: vi.fn(),
    installAutomationPack: vi.fn(),
    schedules: vi.fn(),
    discoveredDevices: vi.fn(),
    claimDiscoveredDevice: vi.fn(),
    history: vi.fn(),
    command: vi.fn(),
    protectedCommand: vi.fn(),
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
    notificationPolicy: vi.fn(),
    updateNotificationPolicy: vi.fn(),
    notificationDestinations: vi.fn(),
    upsertNotificationDestination: vi.fn(),
    deleteNotificationDestination: vi.fn(),
    testNotificationDestination: vi.fn(),
    activity: vi.fn(),
    context: vi.fn(),
    setMode: vi.fn(),
    readNotification: vi.fn(),
  },
}));
export const cap = (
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
export const metadata = {
  protocol: null,
  integration: null,
  address: null,
  manufacturer: null,
  model: null,
  last_seen: null,
  energy_role: null,
};
export const light: Device = {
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
export const lounge: Room = {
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
export const outside: Room = {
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
export const data: AppData = {
  home: {
    id: "home",
    name: "My Home",
    areas: [
      { id: "inside", name: "Apartment" },
      { id: "outside", name: "Exterior" },
    ],
    rooms: [lounge, outside],
    services: [],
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
export const energyOverview: EnergyOverview = {
  generated_at: new Date().toISOString(),
  home_consumption_w: 204,
  measured_consumption_w: 195,
  estimated_consumption_w: 9,
  solar_generation_w: 1420,
  grid_import_w: 0,
  grid_export_w: 806,
  grid_power_calculated: true,
  battery_power_w: -410,
  battery_charge_percent: 68,
  energy_today_kwh: 4.82,
  self_sufficiency_percent: 100,
  sources: [],
  devices: [{ id: "rack", name: "Network Rack", power_w: 72, measured_power_w: 72, estimated_power_w: 0, energy_today_kwh: 1.2, share_percent: 35.3, home_contribution_w: 72, parent_device_id: null, parent_device_name: null, downstream_unmetered_w: 0, metering_warning: null }],
  rooms: [{ id: "r1", name: "Lounge", power_w: 204, measured_power_w: 195, estimated_power_w: 9, energy_today_kwh: 4.82, share_percent: 100, home_contribution_w: 204, parent_device_id: null, parent_device_name: null, downstream_unmetered_w: 0, metering_warning: null }],
};
export const energyTariffSettings: EnergyTariffSettings = {
  provider: "Octopus Energy",
  unit_rate_pence_per_kwh: 24.5,
  standing_charge_pence_per_day: 0,
  monthly_budget_pence: null,
  scheduled_rates: [],
};
export const energyMeterDetail: EnergyMeterDetail = {
  device_id: "rack",
  name: "Network Rack",
  room_name: "Lounge",
  available: true,
  current_power_w: 72,
  home_contribution_w: 72,
  downstream_unmetered_w: 0,
  parent: null,
  children: [],
  setup: { device_id: "rack", placement: "appliance", label: "Network Rack" },
  status: "collecting",
  status_message: "Collecting a baseline for comparisons and unusual-use detection.",
  last_recorded_at: "2026-08-12T12:00:00Z",
  range: "24h",
  unit_rate_minor_per_kwh: 24.5,
  currency: "GBP",
  statistics: {
    minimum_power_w: 68,
    average_power_w: 71,
    peak_power_w: 76,
    always_on_power_w: 68,
    energy_kwh: 1.7,
    previous_energy_kwh: 1.6,
    change_percent: 6.25,
    usage_cost_minor: 41.65,
    standby_cost_minor_per_month: 1199.52,
    recorded_coverage_percent: 96,
  },
  points: [
    { timestamp: "2026-08-12T11:00:00Z", measured_power_w: 70, estimated_power_w: null, duration_minutes: 15, recording_state: "recorded", missing_reason: null },
    { timestamp: "2026-08-12T11:15:00Z", measured_power_w: null, estimated_power_w: null, duration_minutes: 15, recording_state: "missing", missing_reason: "source_unavailable" },
    { timestamp: "2026-08-12T11:30:00Z", measured_power_w: 72, estimated_power_w: null, duration_minutes: 15, recording_state: "recorded", missing_reason: null },
  ],
  forecast: [{ timestamp: "2026-08-12T13:00:00Z", measured_power_w: null, estimated_power_w: 71, duration_minutes: 60, recording_state: "estimated", missing_reason: null }],
  hierarchy_changes: [],
  setup_changes: [],
};
export const energyTariff: EnergyTariff = {
  provider_id: "Octopus Energy",
  provider_name: "Octopus Energy",
  kind: "manual",
  currency: "GBP",
  unit_rate_minor_per_kwh: 24.5,
  standing_charge_minor_per_day: 0,
  estimated: false,
  status: null,
  rates: [],
  updated_at: new Date().toISOString(),
};
export const energyForecast: EnergyForecast = {
  generated_at: new Date().toISOString(),
  timezone: "Europe/London",
  home: {
    scope_id: "home",
    name: "My Home",
    confidence: "medium",
    learned_days: 12,
    next_24h_kwh: 8.4,
    next_7d_kwh: 58.8,
    next_30d_kwh: 252,
    points: [
      { timestamp: "2026-08-12T10:00:00Z", power_w: 195, measured_power_w: 195, estimated_power_w: null, lower_power_w: null, upper_power_w: null, duration_hours: 1, recording_state: "recorded", missing_reason: null },
      { timestamp: "2026-08-12T11:00:00Z", power_w: 320, measured_power_w: null, estimated_power_w: 320, lower_power_w: 250, upper_power_w: 390, duration_hours: 1, recording_state: "estimated", missing_reason: null },
      { timestamp: "2026-08-12T12:00:00Z", power_w: 180, measured_power_w: null, estimated_power_w: 180, lower_power_w: 140, upper_power_w: 220, duration_hours: 1, recording_state: "estimated", missing_reason: null },
    ],
    points_7d: [
      { timestamp: "2026-08-12T14:00:00Z", power_w: 195, measured_power_w: 195, estimated_power_w: null, lower_power_w: null, upper_power_w: null, duration_hours: 4, recording_state: "recorded", missing_reason: null },
      { timestamp: "2026-08-12T18:00:00Z", power_w: 300, measured_power_w: null, estimated_power_w: 300, lower_power_w: 240, upper_power_w: 360, duration_hours: 4, recording_state: "estimated", missing_reason: null },
    ],
    points_30d: [
      { timestamp: "2026-08-12T22:00:00Z", power_w: 195, measured_power_w: 195, estimated_power_w: null, lower_power_w: null, upper_power_w: null, duration_hours: 12, recording_state: "recorded", missing_reason: null },
      { timestamp: "2026-08-13T10:00:00Z", power_w: 180, measured_power_w: null, estimated_power_w: 180, lower_power_w: 140, upper_power_w: 220, duration_hours: 12, recording_state: "estimated", missing_reason: null },
    ],
  },
  rooms: [{
    scope_id: "r1",
    name: "Lounge",
    confidence: "medium",
    learned_days: 12,
    next_24h_kwh: 4.2,
    next_7d_kwh: 29.4,
    next_30d_kwh: 126,
    points: [
      { timestamp: "2026-08-12T10:00:00Z", power_w: 98, measured_power_w: 98, estimated_power_w: null, lower_power_w: null, upper_power_w: null, duration_hours: 1, recording_state: "recorded", missing_reason: null },
      { timestamp: "2026-08-12T11:00:00Z", power_w: 160, measured_power_w: null, estimated_power_w: 160, lower_power_w: 120, upper_power_w: 200, duration_hours: 1, recording_state: "estimated", missing_reason: null },
      { timestamp: "2026-08-12T12:00:00Z", power_w: 90, measured_power_w: null, estimated_power_w: 90, lower_power_w: 70, upper_power_w: 110, duration_hours: 1, recording_state: "estimated", missing_reason: null },
    ],
    points_7d: [
      { timestamp: "2026-08-12T14:00:00Z", power_w: 98, measured_power_w: 98, estimated_power_w: null, lower_power_w: null, upper_power_w: null, duration_hours: 4, recording_state: "recorded", missing_reason: null },
      { timestamp: "2026-08-12T18:00:00Z", power_w: 150, measured_power_w: null, estimated_power_w: 150, lower_power_w: 110, upper_power_w: 190, duration_hours: 4, recording_state: "estimated", missing_reason: null },
    ],
    points_30d: [
      { timestamp: "2026-08-12T22:00:00Z", power_w: 98, measured_power_w: 98, estimated_power_w: null, lower_power_w: null, upper_power_w: null, duration_hours: 12, recording_state: "recorded", missing_reason: null },
      { timestamp: "2026-08-13T10:00:00Z", power_w: 90, measured_power_w: null, estimated_power_w: 90, lower_power_w: 70, upper_power_w: 110, duration_hours: 12, recording_state: "estimated", missing_reason: null },
    ],
  }],
  meters: [{
    scope_id: "rack",
    name: "Network Rack",
    confidence: "low",
    learned_days: 1,
    next_24h_kwh: 1.72,
    next_7d_kwh: 12.04,
    next_30d_kwh: 51.6,
    points: [{ timestamp: "2026-08-12T12:00:00Z", power_w: 72, measured_power_w: null, estimated_power_w: 72, lower_power_w: 50, upper_power_w: 94, duration_hours: 1, recording_state: "estimated", missing_reason: null }],
    points_7d: [{ timestamp: "2026-08-12T16:00:00Z", power_w: 72, measured_power_w: null, estimated_power_w: 72, lower_power_w: 50, upper_power_w: 94, duration_hours: 4, recording_state: "estimated", missing_reason: null }],
    points_30d: [{ timestamp: "2026-08-13T00:00:00Z", power_w: 72, measured_power_w: null, estimated_power_w: 72, lower_power_w: 50, upper_power_w: 94, duration_hours: 12, recording_state: "estimated", missing_reason: null }],
  }],
};
export const networkOverview: NetworkOverview = {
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
export const protectCamera: CameraDevice = {
  id: "protect-camera",
  name: "Balcony camera",
  model: "G5 Flex",
  integration: "unifi_protect",
  live_stream_url: null,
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
export const genericCamera: CameraDevice = {
  ...protectCamera,
  id: "generic:hallway",
  name: "Hallway camera",
  model: "Generic HTTP camera",
  integration: "generic_camera",
  live_stream_url: "/api/cameras/generic%3Ahallway/stream",
  recording: false,
  has_smart_detect: false,
  connected_to: "Direct local HTTP",
  poe_power_w: null,
  channels: [{ id: 0, name: "Live MJPEG", width: 1920, height: 1080, fps: 15 }],
};
export const protectEvent: CameraEvent = {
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
export const mediaOverview: MediaOverview = {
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
export const mediaLibrary: MediaItem[] = [{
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
export const wrap = (ui: ReactNode, path = "/") =>
  render(
    <QueryClientProvider
      client={
        new QueryClient({ defaultOptions: { queries: { retry: false } } })
      }
    >
      <MemoryRouter initialEntries={[path]}><DialogManagerProvider>{ui}</DialogManagerProvider></MemoryRouter>
    </QueryClientProvider>,
  );
beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(authClient.useSession).mockReturnValue({
    data: {
      user: {
        id: "00000000-0000-0000-0000-000000000000",
        username: "local",
        name: "Local Haven",
        role: "owner",
      },
      session: { id: "current-session", assurance: "password_and_passkey" },
    },
    error: null,
    isPending: false,
    refetch: vi.fn(),
  } as never);
  vi.mocked(authClient.signIn.username).mockResolvedValue({
    data: { user: { id: "user-id", username: "luna", name: "Luna" } },
    error: null,
  } as never);
  vi.mocked(authClient.signIn.anonymous).mockResolvedValue({
    data: { user: { id: "guest-id", name: "Guest" } },
    error: null,
  } as never);
  vi.mocked(authClient.signIn.passkey).mockResolvedValue({ data: { user: {} }, error: null } as never);
  vi.mocked(authClient.useListPasskeys).mockReturnValue({
    data: [],
    error: null,
    isPending: false,
    refetch: vi.fn(),
  } as never);
  vi.mocked(authClient.changePassword).mockResolvedValue({ data: { token: null, user: {} }, error: null } as never);
  vi.mocked(authClient.listSessions).mockResolvedValue({ data: [], error: null } as never);
  vi.mocked(authClient.revokeSession).mockResolvedValue({ data: { status: true }, error: null } as never);
  vi.mocked(authClient.revokeOtherSessions).mockResolvedValue({ data: { status: true }, error: null } as never);
  vi.mocked(authClient.revokeSessions).mockResolvedValue({ data: { status: true }, error: null } as never);
  vi.mocked(authClient.twoFactor.generateBackupCodes).mockResolvedValue({ data: { status: true, backupCodes: [] }, error: null } as never);
  vi.mocked(authClient.twoFactor.verifyBackupCode).mockResolvedValue({ data: { token: "recovered", user: {} }, error: null } as never);
  vi.mocked(authClient.passkey.addPasskey).mockResolvedValue({ data: { id: "passkey-id" }, error: null } as never);
  vi.mocked(authClient.passkey.deletePasskey).mockResolvedValue({ data: { status: true }, error: null } as never);
  vi.mocked(authClient.passkey.updatePasskey).mockResolvedValue({ data: { status: true }, error: null } as never);
  vi.mocked(authClient.passkey.listUserPasskeys).mockResolvedValue({ data: [], error: null } as never);
  vi.mocked(authClient.signOut).mockResolvedValue({
    data: { success: true },
    error: null,
  } as never);
  vi.mocked(authClient.admin.listUsers).mockResolvedValue({ data: { users: [], total: 0, limit: 100, offset: 0 }, error: null } as never);
  vi.mocked(authClient.admin.createUser).mockResolvedValue({ data: { user: {} }, error: null } as never);
  vi.mocked(authClient.admin.setUserPassword).mockResolvedValue({ data: { status: true }, error: null } as never);
  vi.mocked(authClient.admin.removeUser).mockResolvedValue({ data: { success: true }, error: null } as never);
  vi.mocked(authClient.admin.setRole).mockResolvedValue({ data: null, error: null } as never);
  vi.mocked(authClient.admin.banUser).mockResolvedValue({ data: null, error: null } as never);
  vi.mocked(authClient.admin.unbanUser).mockResolvedValue({ data: null, error: null } as never);
  vi.mocked(authClient.admin.impersonateUser).mockResolvedValue({ data: null, error: null } as never);
  vi.mocked(authClient.admin.stopImpersonating).mockResolvedValue({ data: null, error: null } as never);
  vi.mocked(authClient.admin.listUserSessions).mockResolvedValue({ data: { sessions: [] }, error: null } as never);
  vi.mocked(authClient.admin.revokeUserSession).mockResolvedValue({ data: { success: true }, error: null } as never);
  vi.mocked(api.guestGrants).mockResolvedValue({ grants: [] });
  vi.mocked(api.auditEvents).mockResolvedValue({ events: [] });
  vi.mocked(api.issueGuestGrant).mockResolvedValue({ grant: { id: "grant", label: "Guest", permissions: ["home:read"], resource_scopes: [], valid_from: new Date().toISOString(), expires_at: new Date(Date.now() + 3_600_000).toISOString(), max_uses: 1, uses: 0, created_by: "owner", revoked_at: null, created_at: new Date().toISOString() }, token: "guest-token" });
  vi.mocked(api.revokeGuestGrant).mockResolvedValue({ success: true });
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
  vi.mocked(api.updateDevice).mockResolvedValue(light);
  vi.mocked(api.updateDeviceControlPolicy).mockResolvedValue(light);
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
  vi.mocked(api.energyMeterTopology).mockResolvedValue({
    config_writable: true,
    meters: [{ device_id: "rack", name: "Network Rack", room_name: "Lounge", power_w: 72, available: true }],
    links: [],
    setups: [{ device_id: "rack", placement: "appliance", label: "Network Rack" }],
    quality: [{ device_id: "rack", status: "ready", first_recorded_at: "2026-08-11T10:00:00Z", last_recorded_at: new Date().toISOString(), recording_coverage_percent: 100, suggested_parent: null }],
    coverage: { score_percent: 100, live_measured_percent: 95.6, modelled_percent: 4.4, recording_coverage_percent: 100, assigned_percent: 35.3, unknown_power_w: 132, issues: [] },
  });
  vi.mocked(api.energyMeterDetail).mockResolvedValue(energyMeterDetail);
  vi.mocked(api.updateEnergyMeterTopology).mockResolvedValue({
    config_writable: true,
    meters: [{ device_id: "rack", name: "Network Rack", room_name: "Lounge", power_w: 72, available: true }],
    links: [],
    setups: [{ device_id: "rack", placement: "appliance", label: "Network Rack" }],
    quality: [{ device_id: "rack", status: "ready", first_recorded_at: "2026-08-11T10:00:00Z", last_recorded_at: new Date().toISOString(), recording_coverage_percent: 100, suggested_parent: null }],
    coverage: { score_percent: 100, live_measured_percent: 95.6, modelled_percent: 4.4, recording_coverage_percent: 100, assigned_percent: 35.3, unknown_power_w: 132, issues: [] },
  });
  vi.mocked(api.setupEnergyMeter).mockImplementation(async (_id, input) => ({
    config_writable: true,
    meters: [{ device_id: "rack", name: "Network Rack", room_name: "Lounge", power_w: 72, available: true }],
    links: input.parent_device_id ? [{ child_device_id: "rack", parent_device_id: input.parent_device_id }] : [],
    setups: [{ device_id: "rack", placement: input.placement, label: input.label }],
    quality: [{ device_id: "rack", status: "learning", first_recorded_at: new Date().toISOString(), last_recorded_at: new Date().toISOString(), recording_coverage_percent: 10, suggested_parent: null }],
    coverage: { score_percent: 65, live_measured_percent: 100, modelled_percent: 0, recording_coverage_percent: 10, assigned_percent: 100, unknown_power_w: 0, issues: [] },
  }));
  vi.mocked(api.energyForecast).mockResolvedValue(energyForecast);
  vi.mocked(api.energyTariffSettings).mockResolvedValue(energyTariffSettings);
  vi.mocked(api.energyTariff).mockResolvedValue(energyTariff);
  vi.mocked(api.energyTariffProviders).mockResolvedValue([]);
  vi.mocked(api.updateEnergyTariffSettings).mockResolvedValue(energyTariffSettings);
  vi.mocked(api.network).mockResolvedValue(networkOverview);
  vi.mocked(api.cameras).mockResolvedValue([protectCamera]);
  vi.mocked(api.protectDiagnostics).mockResolvedValue({ enabled: true, status: "connected", camera_count: 1, online_camera_count: 1, live_view_available: true, event_timeline_available: true, management_access: "allowed", detail: "All local camera access is available." });
  vi.mocked(api.updateCameraRecording).mockResolvedValue();
  vi.mocked(api.cameraEvents).mockResolvedValue([protectEvent]);
  vi.mocked(api.media).mockResolvedValue(mediaOverview);
  vi.mocked(api.mediaLibrary).mockResolvedValue(mediaLibrary);
  vi.mocked(api.dlnaServers).mockResolvedValue([]);
  vi.mocked(api.dlnaBrowse).mockResolvedValue({ server_id: "server", object_id: "0", number_returned: 0, total_matches: 0, items: [] });
  vi.mocked(api.playDlnaResource).mockResolvedValue({ renderer_id: "renderer", title: "Track", resource_url: "http://media.local/track.mp3", mime_type: "audio/mpeg", protocol_info: "http-get:*:audio/mpeg:*" });
  vi.mocked(api.radioStations).mockResolvedValue([]);
  vi.mocked(api.radioFacets).mockResolvedValue({
    tags: [{ value: "pop", label: "Pop", station_count: 100 }],
    languages: [{ value: "english", label: "English", station_count: 200 }],
    countries: [{ value: "GB", label: "United Kingdom", station_count: 80 }],
  });
  vi.mocked(api.radioPlayback).mockResolvedValue({ url: "https://radio.example/live.mp3", mime_type: "audio/mpeg" });
  vi.mocked(api.googleTts).mockResolvedValue({
    enabled: true,
    default_language: "en-gb",
    default_tld: "co.uk",
    supported_languages: ["en", "en-gb", "fr-ca"],
    suggested_tlds: ["com", "co.uk", "ca"],
    renderer_automation_ready: true,
  });
  vi.mocked(api.synthesizeSpeech).mockResolvedValue({
    id: "4beed829-2021-4747-b435-b375016069a7",
    audio_url: "/api/media/tts/audio/4beed829-2021-4747-b435-b375016069a7",
    mime_type: "audio/mpeg",
    expires_at: new Date(Date.now() + 60_000).toISOString(),
  });
  vi.mocked(api.mediaCommand).mockResolvedValue();
  vi.mocked(api.mediaAutomationReadiness).mockResolvedValue({ location_configured: true, scenes_available: true, players_available: true, cameras_available: true });
  vi.mocked(api.createMediaAutomationPreset).mockResolvedValue([]);
  vi.mocked(api.integrationControllers).mockResolvedValue([
    { id: "zigbee", name: "Native Zigbee", enabled: false, status: "disabled", detail: "Enable after connecting a coordinator." },
    { id: "matter", name: "Matter controller", enabled: false, status: "disabled", detail: "Enable after a fabric is available." },
    { id: "bluetooth", name: "Bluetooth / BTHome", enabled: true, status: "connected", detail: "Direct local advertisements." },
  ]);
  vi.mocked(api.psnOverview).mockResolvedValue({
    available: true,
    online_id: "HavenPlayer",
    online: true,
    current_game: "Astro's Playroom",
    active_platform: "PS5",
    playstation_plus: true,
    registered_console_count: 1,
    trophy_level: 123,
    trophy_progress: 42,
    bronze_trophies: 10,
    silver_trophies: 4,
    gold_trophies: 2,
    platinum_trophies: 1,
    latest_trophy: {
      name: "A Great Height",
      detail: "Reached the summit.",
      icon_url: null,
      trophy_type: "gold",
      earned_rate: "12.5",
      earned_at: "2026-08-12T11:00:00Z",
      game_name: "Astro's Playroom",
      game_icon_url: null,
      platform: "PS5",
    },
    last_online: "2026-08-12T12:00:00Z",
    updated_at: "2026-08-12T12:01:00Z",
  });
  vi.mocked(api.appleTvController).mockResolvedValue({ enabled: false, status: "disabled", detail: "Enable Apple TV to discover local Apple media devices.", devices: [] });
  vi.mocked(api.integrationSettings).mockResolvedValue({
    config_writable: true,
    apple_tv: { enabled: false, scan_seconds: 30, search_seconds: 5 },
    bluetooth: { enabled: true, adapter: "auto", active_scan: false, encrypted_device_count: 0, gatt_device_count: 0 },
    zigbee: { enabled: false, transport: "tcp://zigbee.local:6638", channel: 15 },
    matter: { enabled: false, discovery_seconds: 5, production_attestation: false, allow_test_roots: false, paa_roots: "", cd_roots: "", paa_roots_configured: false, cd_roots_configured: false, thread_credentials_configured: false, wifi_credentials_configured: false },
    thread: { enabled: false, scan_seconds: 60, search_seconds: 5 },
    homekit: { enabled: false, pairing_storage: "data/homekit/controller.json" },
    zwave: { enabled: false, serial_port: "/dev/ttyACM0", driver_script: "../zwave-driver/driver.mjs", cache_dir: "data/zwave/cache", security_keys_configured: false },
    shelly: { enabled: false, poll_seconds: 15, timeout_seconds: 8, devices: [] },
    tasmota: { enabled: false, poll_seconds: 10, timeout_seconds: 8, devices: [] },
    esphome: { enabled: false, reconnect_seconds: 5, connect_timeout_seconds: 10, devices: [] },
    wled: { enabled: false, poll_seconds: 30, reconnect_seconds: 5, timeout_seconds: 8, devices: [] },
    hue: { enabled: false, poll_seconds: 60, reconnect_seconds: 5, timeout_seconds: 10, bridges: [] },
    wiz: { enabled: false, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3, devices: [] },
    lifx: { enabled: false, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3, transition_ms: 300, devices: [] },
    google_cast: { enabled: false, scan_seconds: 30, search_seconds: 3 },
    ipp: { enabled: false, discovery_seconds: 300, search_seconds: 4, timeout_seconds: 8, verify_tls: false },
    rpi_power: { enabled: false, poll_seconds: 30 },
    roku: { enabled: false, scan_seconds: 30, search_seconds: 3, timeout_seconds: 5 },
    psn: { enabled: false, npsso_configured: false, poll_seconds: 60, timeout_seconds: 15 },
    upnp: { enabled: false, scan_seconds: 300, search_seconds: 3, timeout_seconds: 5 },
    onvif: { enabled: false, discovery_enabled: true, scan_seconds: 300, search_seconds: 3, poll_seconds: 30, event_pull_seconds: 10, subscription_seconds: 300, timeout_seconds: 15, ffmpeg_path: "ffmpeg", cameras: [] },
    sonos: { enabled: false, scan_seconds: 300, search_seconds: 3, poll_seconds: 5, timeout_seconds: 5 },
    samsung_tv: { enabled: false, discovery_enabled: true, scan_seconds: 30, search_seconds: 3, timeout_seconds: 5, token_storage: "data/samsung-tv-tokens.json", devices: [] },
    snmp: { enabled: false, poll_seconds: 30, timeout_seconds: 5, devices: [] },
    gdacs: { enabled: false, poll_seconds: 360, minimum_alert_level: "orange" },
    github: { enabled: false, owner: "", repository: "", token_configured: false, poll_seconds: 600 },
    smartthings: { enabled: false, access_token_configured: false, poll_seconds: 60, timeout_seconds: 20 },
    switchbot: { enabled: false, token_configured: false, secret_configured: false, poll_seconds: 60, timeout_seconds: 15 },
    tahoma: { enabled: false, host: "", token_configured: false, verify_tls: false, poll_seconds: 60, timeout_seconds: 10 },
    flo: { enabled: false, username: "", password_configured: false, poll_seconds: 60, timeout_seconds: 20 },
    doorbird: { enabled: false, poll_seconds: 30, timeout_seconds: 10, devices: [] },
    tuya: { enabled: false, region: "central_europe", access_id: "", access_secret_configured: false, user_id: "", poll_seconds: 60, timeout_seconds: 20 },
    smart_life: { enabled: false, region: "central_europe", access_id: "", access_secret_configured: false, user_id: "", poll_seconds: 60, timeout_seconds: 20 },
    tp_link: { enabled: false, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, poll_seconds: 10, timeout_seconds: 5, devices: [] },
    reolink: { enabled: false, poll_seconds: 10, timeout_seconds: 10, cameras: [] },
    roborock: { enabled: false, email: "", account_connected: false, poll_seconds: 60, timeout_seconds: 20 },
    ring: { enabled: false, username: "", account_connected: false, poll_seconds: 30, timeout_seconds: 20 },
    nest: { enabled: false, project_id: "", client_id: "", redirect_uri: "", subscription_name: "", client_secret_configured: false, account_connected: false, poll_seconds: 60, event_poll_seconds: 10, timeout_seconds: 20 },
    netatmo: { enabled: false, client_id: "", redirect_uri: "", scopes: "read_thermostat", webhook_url: "", client_secret_configured: false, account_connected: false, webhook_secret_configured: false, poll_seconds: 300, event_poll_seconds: 60, timeout_seconds: 20 },
    nuki: { enabled: false, poll_seconds: 30, timeout_seconds: 10, bridges: [] },
    bosch_shc: { enabled: false, poll_seconds: 300, timeout_seconds: 15, long_poll_seconds: 30, controllers: [] },
    august: { enabled: false, client_id: "", redirect_uri: "", client_secret_configured: false, account_connected: false, poll_seconds: 30, timeout_seconds: 20 },
    yale: { enabled: false, client_id: "", redirect_uri: "", client_secret_configured: false, account_connected: false, poll_seconds: 30, timeout_seconds: 20 },
    tfl: { enabled: false, app_key_configured: false, line_ids: ["victoria", "central", "jubilee"], poll_seconds: 30 },
    rail: { enabled: false, eurostar_enabled: false, sncf_enabled: false, poll_seconds: 30, static_refresh_hours: 12 },
    usgs_earthquakes: { enabled: false, poll_seconds: 60 },
  });
  vi.mocked(api.registerHueBridge).mockResolvedValue({ app_key: "app", client_key: "client" });
  vi.mocked(api.discoverHueBridges).mockResolvedValue([]);
  vi.mocked(api.discoverShellyDevices).mockResolvedValue([]);
  vi.mocked(api.discoverTpLinkDevices).mockResolvedValue([]);
  vi.mocked(api.discoverOnvifCameras).mockResolvedValue([]);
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
    generated_at: "2026-08-15T08:00:00Z",
    unit: "°C",
    points: Array.from({ length: 168 }, (_, index) => ({
      timestamp: new Date(Date.UTC(2026, 7, 15, 8 + index)).toISOString(),
      condition: index % 48 < 24 ? "partly_cloudy" : "rainy",
      temperature: 15.2 + Math.sin((index % 24) / 24 * Math.PI * 2) * 6,
      temperature_low: 9.2,
      precipitation_probability: (index % 24) * 2,
      wind_speed: 9 + index % 8,
      wind_bearing: 215,
      humidity: 60 + index % 20,
      pressure: 1016 + index % 9,
      cloud_coverage: 40 + index % 50,
      precipitation: index % 48 < 24 ? 0 : 0.4,
      dew_point: 11,
      uv_index: index % 24 < 12 ? 2 : 0,
      visibility: 20_000,
    })),
  });
  vi.mocked(api.sun).mockResolvedValue(null);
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
      recording_state: "recorded",
      missing_reason: null,
      recovered_change: null,
    },
  ]);
  vi.mocked(api.notifications).mockResolvedValue([]);
  const notificationPolicy = { config_writable: true, title: "Haven", default_priority: "normal" as const, quiet_hours_priority: "low" as const, critical_keywords: ["smoke", "water leak"], high_priority_keywords: ["alarm"], sound: "default", critical_volume: 1, max_attempts: 3, retry_seconds: 2, expiration_minutes: 15 };
  vi.mocked(api.notificationPolicy).mockResolvedValue(notificationPolicy);
  vi.mocked(api.updateNotificationPolicy).mockImplementation(async (input) => ({ config_writable: true, ...input }));
  const notificationDestinations: NotificationDestinations = {
    config_writable: true,
    destinations: [{
      id: "brrr",
      enabled: true,
      kind: "brrr",
      configured: true,
      editable: true,
      features: ["title", "priority", "sound", "expiry", "reliable_delivery"],
      base_url: null,
      recipient: null,
      topic: null,
    }, {
      id: "family-chat",
      enabled: true,
      kind: "discord" as const,
      configured: true,
      editable: true,
      features: ["title", "priority", "expiry", "reliable_delivery"],
      base_url: null,
      recipient: null,
      topic: null,
    }],
  };
  vi.mocked(api.notificationDestinations).mockResolvedValue(notificationDestinations);
  vi.mocked(api.upsertNotificationDestination).mockResolvedValue(notificationDestinations);
  vi.mocked(api.deleteNotificationDestination).mockResolvedValue({ config_writable: true, destinations: [] });
  vi.mocked(api.testNotificationDestination).mockResolvedValue();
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
  vi.mocked(api.protectedCommand).mockResolvedValue({});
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
