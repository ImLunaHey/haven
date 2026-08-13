import type {
  Automation,
  AutomationInput,
  AutomationRun,
  ActivityEntry,
  HistoryPoint,
  Home,
  HouseholdContext,
  Notification,
  NotificationPolicySettings,
  NotificationDestinations,
  UpdateNotificationPolicyInput,
  UpsertNotificationDestinationInput,
  Scene,
  SceneInput,
  ScheduledRoutine,
  DiscoveredDevice,
  Health,
  ClaimDeviceInput,
  Device,
  DeviceControlPolicy,
  UpdateDeviceInput,
  Value,
  AuthStatus,
  BackupSummary,
  Area,
  AreaInput,
  Room,
  RoomInput,
  CalendarEvent,
  CalendarEventInput,
  TodoItem,
  TodoInput,
  ConversationResponse,
  WeatherForecast,
  SunOverview,
  EnergyOverview,
  EnergyMeterTopology,
  EnergyMeterDetail,
  UpdateEnergyMeterLinksInput,
  UpdateEnergyMeterSetupInput,
  EnergyForecast,
  EnergyTariffSettings,
  EnergyTariff,
  EnergyTariffProvider,
  UpdateEnergyTariffInput,
  NetworkOverview,
  DeviceDetail,
  DeviceCertification,
  CameraDevice,
  CameraEvent,
  CameraRecordingInput,
  ProtectDiagnostics,
  MediaOverview,
  MediaItem,
  MediaCommand,
  MediaAutomationPresetInput,
  MediaAutomationReadiness,
  IntegrationControllerStatus,
  PsnOverview,
  IntegrationSettings,
  UpdateIntegrationSettingsInput,
  ZigbeeCommissioningStatus,
  StartZigbeeCommissioningInput,
  CreateZigbeeNetworkInput,
  ZigbeeBackupStatus,
  ZigbeeOtaStatus,
  AutomationSuggestion,
  AutomationPack,
  VirtualDeviceTemplateInfo,
  CreateVirtualDeviceInput,
  MatterCommissioningStatus,
  MatterCommissionInput,
  MatterCommissionableNode,
  ThreadNetworkStatus,
  HomeKitControllerStatus,
  HomeKitPairInput,
  ZWaveControllerStatus,
  ZWaveOperationInput,
  ZWaveBackupStatus,
  ZWaveNetworkBackup,
  RestoreZWaveNetworkInput,
  HueRegistrationInput,
  HueRegistrationResult,
  HueBridgeCandidate,
  ShellyCandidate,
  DlnaServer,
  DlnaBrowseResult,
  DlnaPlaybackInput,
  DlnaPlaybackResult,
  DlnaSortOrder,
  RadioStation,
  RadioFacets,
  RadioPlayback,
  RadioStationFilter,
  GoogleTtsInfo,
  TtsSynthesisInput,
  TtsSynthesis,
  OnvifCameraDetails,
  OnvifCameraCandidate,
  OnvifImagingInput,
  OnvifPtzInput,
  SonosOverview,
  SonosFavoriteSummary,
  SonosFavoritePlaybackInput,
  SonosGroupCommandInput,
  SonosGroupingInput,
  SonosQueueAddInput,
  SonosAlarmInput,
  SonosAlarmSummary,
  UpnpGatewayOverview,
  UpnpPortMappingInput,
  DeleteUpnpPortMappingInput,
  AppleTvControllerState,
  AppleTvPairStartInput,
  AppleTvPairStartResult,
  AppleTvPairFinishInput,
  AppleTvPairFinishResult,
  AppleTvForgetInput,
  SamsungTvAuthorizationInput,
  SamsungTvDeviceSummary,
  WorldOverview,
} from "./types";
async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const r = await fetch(path, {
    ...init,
    headers: { "content-type": "application/json", ...init?.headers },
  });
  if (!r.ok) {
    const detail = await r.text();
    throw new Error(detail || `Request failed (${r.status})`);
  }
  return r.json() as Promise<T>;
}
async function requestStatus(path: string, init?: RequestInit): Promise<void> {
  const response = await fetch(path, init);
  if (!response.ok) throw new Error(`Request failed (${response.status})`);
}
export const api = {
  authStatus: () => request<AuthStatus>("/api/auth/status"),
  login: (username: string, password: string) =>
    request<AuthStatus>("/api/auth/login", {
      method: "POST",
      body: JSON.stringify({ username, password }),
    }),
  logout: () => requestStatus("/api/auth/logout", { method: "POST" }),
  exportBackup: async () => {
    const response = await fetch("/api/backups/export");
    if (!response.ok) throw new Error(`Request failed (${response.status})`);
    return response.blob();
  },
  restoreBackup: async (file: File) => {
    const response = await fetch("/api/backups/restore", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: await file.text(),
    });
    if (!response.ok) throw new Error(`Request failed (${response.status})`);
    return response.json() as Promise<BackupSummary>;
  },
  health: () => request<Health>("/api/health"),
  home: () => request<Home>("/api/home"),
  world: () => request<WorldOverview>("/api/world"),
  deviceDetail: (id: string) => request<DeviceDetail>(`/api/devices/${id}/details`),
  updateDevice: (id: string, input: UpdateDeviceInput) =>
    request<Device>(`/api/devices/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  updateDeviceControlPolicy: (id: string, controlPolicy: DeviceControlPolicy) =>
    request<Device>(`/api/devices/${id}/control-policy`, {
      method: "PUT",
      body: JSON.stringify({ control_policy: controlPolicy }),
    }),
  certifications: () => request<DeviceCertification[]>("/api/certifications"),
  deviceCertification: (id: string) => request<DeviceCertification>(`/api/devices/${id}/certification`),
  runDeviceCertification: (id: string) => request<DeviceCertification>(`/api/devices/${id}/certification`, { method: "POST" }),
  deviceAutomationSuggestions: (id: string) =>
    request<AutomationSuggestion[]>(`/api/devices/${id}/automation-suggestions`),
  installDeviceAutomationSuggestion: (id: string, key: string) =>
    request<Automation[]>(`/api/devices/${id}/automation-suggestions/${encodeURIComponent(key)}`, {
      method: "POST",
    }),
  automationPacks: () => request<AutomationPack[]>("/api/automation-packs"),
  installAutomationPack: (id: string) =>
    request<Automation[]>(`/api/automation-packs/${encodeURIComponent(id)}/install`, { method: "POST" }),
  virtualDeviceTemplates: () =>
    request<VirtualDeviceTemplateInfo[]>("/api/virtual-devices/templates"),
  createVirtualDevice: (input: CreateVirtualDeviceInput) =>
    request<Device>("/api/virtual-devices", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  deleteVirtualDevice: (id: string) =>
    requestStatus(`/api/virtual-devices/${id}`, { method: "DELETE" }),
  energy: () => request<EnergyOverview>("/api/energy"),
  energyMeterTopology: () => request<EnergyMeterTopology>("/api/energy/meters"),
  energyMeterDetail: (id: string, range: "24h" | "7d" | "30d") =>
    request<EnergyMeterDetail>(`/api/energy/meters/${encodeURIComponent(id)}?range=${range}`),
  updateEnergyMeterTopology: (input: UpdateEnergyMeterLinksInput) =>
    request<EnergyMeterTopology>("/api/energy/meters", {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  setupEnergyMeter: (id: string, input: UpdateEnergyMeterSetupInput) =>
    request<EnergyMeterTopology>(`/api/energy/meters/${encodeURIComponent(id)}/setup`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  energyForecast: () => request<EnergyForecast>("/api/energy/forecast"),
  energyTariffSettings: () => request<EnergyTariffSettings>("/api/energy/settings"),
  energyTariff: () => request<EnergyTariff>("/api/energy/tariff"),
  energyTariffProviders: () => request<EnergyTariffProvider[]>("/api/energy/providers"),
  updateEnergyTariffSettings: (input: UpdateEnergyTariffInput) =>
    request<EnergyTariffSettings>("/api/energy/settings", {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  network: () => request<NetworkOverview>("/api/network"),
  upnpGateways: () => request<UpnpGatewayOverview>("/api/network/upnp-gateways"),
  createUpnpPortMapping: (gatewayId: string, input: UpnpPortMappingInput) =>
    request<UpnpGatewayOverview>(`/api/network/upnp-gateways/${encodeURIComponent(gatewayId)}/port-mappings`, {
      method: "POST",
      body: JSON.stringify(input),
    }),
  deleteUpnpPortMapping: (gatewayId: string, input: DeleteUpnpPortMappingInput) =>
    request<UpnpGatewayOverview>(`/api/network/upnp-gateways/${encodeURIComponent(gatewayId)}/port-mappings`, {
      method: "DELETE",
      body: JSON.stringify(input),
    }),
  cameras: () => request<CameraDevice[]>("/api/cameras"),
  onvifCameraDetails: (id: string) =>
    request<OnvifCameraDetails>(`/api/cameras/${encodeURIComponent(id)}/onvif`),
  onvifPtz: (id: string, input: OnvifPtzInput) =>
    requestStatus(`/api/cameras/${encodeURIComponent(id)}/onvif/ptz`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  updateOnvifImaging: (id: string, input: OnvifImagingInput) =>
    requestStatus(`/api/cameras/${encodeURIComponent(id)}/onvif/imaging`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  discoverOnvifCameras: () =>
    request<OnvifCameraCandidate[]>("/api/integrations/onvif/discover"),
  protectDiagnostics: () => request<ProtectDiagnostics>("/api/integrations/unifi-protect/diagnostics"),
  updateCameraRecording: (id: string, input: CameraRecordingInput) =>
    requestStatus(`/api/cameras/${id}/recording`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  cameraEvents: (cameraId?: string, limit = 100) => {
    const params = new URLSearchParams({ limit: String(limit) });
    if (cameraId) params.set("camera_id", cameraId);
    return request<CameraEvent[]>(`/api/camera-events?${params}`);
  },
  media: () => request<MediaOverview>("/api/media"),
  mediaLibrary: () => request<MediaItem[]>("/api/media/library"),
  sonos: () => request<SonosOverview>("/api/media/sonos"),
  sonosFavorites: () => request<SonosFavoriteSummary[]>("/api/media/sonos/favorites"),
  sonosQueue: (groupId: string, start = 0, count = 100) => {
    const params = new URLSearchParams({ start: String(start), count: String(count) });
    return request<DlnaBrowseResult>(`/api/media/sonos/groups/${encodeURIComponent(groupId)}/queue?${params}`);
  },
  commandSonosGroup: (groupId: string, input: SonosGroupCommandInput) =>
    requestStatus(`/api/media/sonos/groups/${encodeURIComponent(groupId)}/command`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  groupSonosPlayer: (playerId: string, input: SonosGroupingInput) =>
    requestStatus(`/api/media/sonos/players/${encodeURIComponent(playerId)}/group`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  playSonosFavorite: (favoriteId: string, input: SonosFavoritePlaybackInput) =>
    requestStatus(`/api/media/sonos/favorites/${encodeURIComponent(favoriteId)}/play`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  addSonosQueueItem: (groupId: string, input: SonosQueueAddInput) =>
    requestStatus(`/api/media/sonos/groups/${encodeURIComponent(groupId)}/queue`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  createSonosAlarm: (input: SonosAlarmInput) =>
    request<SonosAlarmSummary>("/api/media/sonos/alarms", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateSonosAlarm: (id: number, input: SonosAlarmInput) =>
    request<SonosAlarmSummary>(`/api/media/sonos/alarms/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteSonosAlarm: (id: number) =>
    requestStatus(`/api/media/sonos/alarms/${id}`, { method: "DELETE" }),
  setSonosAlarmEnabled: (id: number, enabled: boolean) =>
    request<SonosAlarmSummary>(`/api/media/sonos/alarms/${id}`, {
      method: "PATCH",
      body: JSON.stringify({ enabled }),
    }),
  dlnaServers: () => request<DlnaServer[]>("/api/media/dlna/servers"),
  dlnaBrowse: (serverId: string, objectId = "0", start = 0, count = 100, search = "", sort: DlnaSortOrder = "default") => {
    const params = new URLSearchParams({ object_id: objectId, start: String(start), count: String(count) });
    if (search.trim()) params.set("search", search.trim());
    if (sort !== "default") params.set("sort", sort);
    return request<DlnaBrowseResult>(`/api/media/dlna/servers/${encodeURIComponent(serverId)}/browse?${params}`);
  },
  playDlnaResource: (input: DlnaPlaybackInput) =>
    request<DlnaPlaybackResult>("/api/media/dlna/play", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  radioStations: (filter: RadioStationFilter = {}) => {
    const params = new URLSearchParams();
    Object.entries(filter).forEach(([key, value]) => {
      if (value !== undefined && value !== false && value !== "") params.set(key, String(value));
    });
    const query = params.toString();
    return request<RadioStation[]>(`/api/media/radio/stations${query ? `?${query}` : ""}`);
  },
  radioFacets: () => request<RadioFacets>("/api/media/radio/facets"),
  radioPlayback: (stationId: string) =>
    request<RadioPlayback>(`/api/media/radio/stations/${encodeURIComponent(stationId)}/playback`, { method: "POST" }),
  googleTts: () => request<GoogleTtsInfo>("/api/media/tts"),
  synthesizeSpeech: (input: TtsSynthesisInput) =>
    request<TtsSynthesis>("/api/media/tts", { method: "POST", body: JSON.stringify(input) }),
  mediaCommand: (sessionId: string, command: MediaCommand) =>
    requestStatus(`/api/media/sessions/${sessionId}/command`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(command),
    }),
  mediaAutomationReadiness: () => request<MediaAutomationReadiness>("/api/automations/presets/media/readiness"),
  createMediaAutomationPreset: (input: MediaAutomationPresetInput) =>
    request<Automation[]>("/api/automations/presets/media", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  integrationControllers: () => request<IntegrationControllerStatus[]>("/api/integrations/controllers"),
  psnOverview: () => request<PsnOverview | null>("/api/integrations/psn"),
  integrationSettings: () => request<IntegrationSettings>("/api/integrations/settings"),
  appleTvController: () => request<AppleTvControllerState>("/api/integrations/apple-tv"),
  startAppleTvPairing: (input: AppleTvPairStartInput) =>
    request<AppleTvPairStartResult>("/api/integrations/apple-tv/pair/start", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  finishAppleTvPairing: (input: AppleTvPairFinishInput) =>
    request<AppleTvPairFinishResult>("/api/integrations/apple-tv/pair/finish", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  forgetAppleTv: (input: AppleTvForgetInput) =>
    requestStatus("/api/integrations/apple-tv/forget", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  samsungTvDevices: () =>
    request<SamsungTvDeviceSummary[]>("/api/integrations/samsung-tv"),
  authorizeSamsungTv: (input: SamsungTvAuthorizationInput) =>
    request<SamsungTvDeviceSummary>("/api/integrations/samsung-tv/authorize", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  forgetSamsungTvAuthorization: (input: SamsungTvAuthorizationInput) =>
    request<SamsungTvDeviceSummary>("/api/integrations/samsung-tv/forget", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateIntegrationSettings: (input: UpdateIntegrationSettingsInput) =>
    request<IntegrationSettings>("/api/integrations/settings", {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  registerHueBridge: (input: HueRegistrationInput) =>
    request<HueRegistrationResult>("/api/integrations/hue/register", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  discoverHueBridges: () => request<HueBridgeCandidate[]>("/api/integrations/hue/discover"),
  discoverShellyDevices: () => request<ShellyCandidate[]>("/api/integrations/shelly/discover"),
  matterCommissioning: () =>
    request<MatterCommissioningStatus>("/api/integrations/matter/commissioning"),
  discoverMatterDevices: () =>
    request<MatterCommissionableNode[]>("/api/integrations/matter/discovery"),
  threadNetwork: () => request<ThreadNetworkStatus>("/api/integrations/thread"),
  commissionMatterDevice: (input: MatterCommissionInput) =>
    request<MatterCommissioningStatus>("/api/integrations/matter/commissioning", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  homeKitController: () => request<HomeKitControllerStatus>("/api/integrations/homekit"),
  discoverHomeKit: () =>
    request<HomeKitControllerStatus>("/api/integrations/homekit", { method: "POST" }),
  pairHomeKit: (input: HomeKitPairInput) =>
    request<HomeKitControllerStatus>("/api/integrations/homekit/pair", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  zWaveController: () => request<ZWaveControllerStatus>("/api/integrations/zwave"),
  operateZWave: (input: ZWaveOperationInput) =>
    request<ZWaveControllerStatus>("/api/integrations/zwave", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  zWaveBackupStatus: () => request<ZWaveBackupStatus>("/api/integrations/zwave/backup"),
  createZWaveBackup: () =>
    request<ZWaveBackupStatus>("/api/integrations/zwave/backup", { method: "POST" }),
  exportZWaveBackup: async () => {
    const backup = await request<ZWaveNetworkBackup>("/api/integrations/zwave/backup/export");
    return new Blob([JSON.stringify(backup, null, 2)], { type: "application/json" });
  },
  restoreZWaveBackup: async (file: File) => {
    const backup = JSON.parse(await file.text()) as ZWaveNetworkBackup;
    const input: RestoreZWaveNetworkInput = {
      confirmation: "RESTORE Z-WAVE NETWORK",
      backup,
    };
    return request<ZWaveControllerStatus>("/api/integrations/zwave/backup", {
      method: "PUT",
      body: JSON.stringify(input),
    });
  },
  zigbeeCommissioning: () =>
    request<ZigbeeCommissioningStatus>("/api/integrations/zigbee/commissioning"),
  startZigbeeCommissioning: (input: StartZigbeeCommissioningInput) =>
    request<ZigbeeCommissioningStatus>("/api/integrations/zigbee/commissioning", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  stopZigbeeCommissioning: () =>
    request<ZigbeeCommissioningStatus>("/api/integrations/zigbee/commissioning", {
      method: "DELETE",
    }),
  createZigbeeNetwork: (input: CreateZigbeeNetworkInput) =>
    request<ZigbeeCommissioningStatus>("/api/integrations/zigbee/network", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  zigbeeBackupStatus: () =>
    request<ZigbeeBackupStatus>("/api/integrations/zigbee/backup"),
  exportZigbeeBackup: async () => {
    const response = await fetch("/api/integrations/zigbee/backup/export");
    if (!response.ok) throw new Error(`Request failed (${response.status})`);
    return response.blob();
  },
  restoreZigbeeNetwork: async (file: File) => {
    const backup: unknown = JSON.parse(await file.text());
    return request<ZigbeeCommissioningStatus>("/api/integrations/zigbee/backup", {
      method: "POST",
      body: JSON.stringify({
        confirmation: "RESTORE ZIGBEE NETWORK",
        backup,
      }),
    });
  },
  zigbeeOtaStatus: (deviceId: string) =>
    request<ZigbeeOtaStatus>(`/api/devices/${deviceId}/firmware`),
  startZigbeeOta: async (deviceId: string, file: File) => {
    const response = await fetch(`/api/devices/${deviceId}/firmware`, {
      method: "POST",
      headers: { "content-type": "application/octet-stream" },
      body: file,
    });
    if (!response.ok) throw new Error(`Request failed (${response.status})`);
    return response.json() as Promise<ZigbeeOtaStatus>;
  },
  cancelZigbeeOta: (deviceId: string) =>
    request<ZigbeeOtaStatus>(`/api/devices/${deviceId}/firmware`, { method: "DELETE" }),
  createArea: (input: AreaInput) =>
    request<Area>("/api/areas", { method: "POST", body: JSON.stringify(input) }),
  updateArea: (id: string, input: AreaInput) =>
    request<Area>(`/api/areas/${id}`, { method: "PUT", body: JSON.stringify(input) }),
  deleteArea: (id: string) => requestStatus(`/api/areas/${id}`, { method: "DELETE" }),
  updateRoom: (id: string, input: RoomInput) =>
    request<Room>(`/api/rooms/${id}`, { method: "PUT", body: JSON.stringify(input) }),
  calendar: () => request<CalendarEvent[]>("/api/calendar"),
  createCalendarEvent: (input: CalendarEventInput) =>
    request<CalendarEvent>("/api/calendar", { method: "POST", body: JSON.stringify(input) }),
  updateCalendarEvent: (id: string, input: CalendarEventInput) =>
    request<CalendarEvent>(`/api/calendar/${id}`, { method: "PUT", body: JSON.stringify(input) }),
  deleteCalendarEvent: (id: string) => requestStatus(`/api/calendar/${id}`, { method: "DELETE" }),
  todos: () => request<TodoItem[]>("/api/todos"),
  createTodo: (input: TodoInput) =>
    request<TodoItem>("/api/todos", { method: "POST", body: JSON.stringify(input) }),
  updateTodo: (id: string, input: TodoInput) =>
    request<TodoItem>(`/api/todos/${id}`, { method: "PUT", body: JSON.stringify(input) }),
  deleteTodo: (id: string) => requestStatus(`/api/todos/${id}`, { method: "DELETE" }),
  conversation: (text: string) =>
    request<ConversationResponse>("/api/conversation", { method: "POST", body: JSON.stringify({ text }) }),
  weather: (hours = 48) => request<WeatherForecast>(`/api/weather?hours=${hours}`),
  sun: () => request<SunOverview | null>("/api/sun"),
  scenes: () => request<Scene[]>("/api/scenes"),
  automations: () => request<Automation[]>("/api/automations"),
  schedules: () => request<ScheduledRoutine[]>("/api/schedules"),
  discoveredDevices: () =>
    request<DiscoveredDevice[]>("/api/integrations/discovered"),
  claimDiscoveredDevice: (input: ClaimDeviceInput) =>
    request<Device>("/api/integrations/discovered/claim", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  history: (id: string, range = "24h") =>
    request<HistoryPoint[]>(`/api/history?capability_id=${id}&range=${range}`),
  command: (device: string, capability: string, value: Value) =>
    request(`/api/devices/${device}/capabilities/${capability}`, {
      method: "POST",
      body: JSON.stringify({ value }),
    }),
  protectedCommand: (device: string, capability: string, value: Value) =>
    request(`/api/devices/${device}/capabilities/${capability}/protected-command`, {
      method: "POST",
      body: JSON.stringify({ value }),
    }),
  activateScene: (id: string) =>
    requestStatus(`/api/scenes/${id}/activate`, { method: "POST" }),
  createScene: (input: SceneInput) =>
    request<Scene>("/api/scenes", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateScene: (id: string, input: SceneInput) =>
    request<Scene>(`/api/scenes/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteScene: (id: string) =>
    requestStatus(`/api/scenes/${id}`, { method: "DELETE" }),
  runAutomation: (id: string) =>
    requestStatus(`/api/automations/${id}/run`, { method: "POST" }),
  createAutomation: (input: AutomationInput) =>
    request<Automation>("/api/automations", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateAutomation: (id: string, input: AutomationInput) =>
    request<Automation>(`/api/automations/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteAutomation: (id: string) =>
    requestStatus(`/api/automations/${id}`, { method: "DELETE" }),
  runs: (id: string) => request<AutomationRun[]>(`/api/automations/${id}/runs`),
  notifications: () => request<Notification[]>("/api/notifications"),
  notificationPolicy: () => request<NotificationPolicySettings>("/api/notifications/policy"),
  updateNotificationPolicy: (input: UpdateNotificationPolicyInput) =>
    request<NotificationPolicySettings>("/api/notifications/policy", {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  notificationDestinations: () =>
    request<NotificationDestinations>("/api/notifications/destinations"),
  upsertNotificationDestination: (id: string, input: UpsertNotificationDestinationInput) =>
    request<NotificationDestinations>(`/api/notifications/destinations/${encodeURIComponent(id)}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteNotificationDestination: (id: string) =>
    request<NotificationDestinations>(`/api/notifications/destinations/${encodeURIComponent(id)}`, {
      method: "DELETE",
    }),
  testNotificationDestination: (id: string) =>
    requestStatus(`/api/notifications/destinations/${encodeURIComponent(id)}/test`, { method: "POST" }),
  activity: () => request<ActivityEntry[]>("/api/activity"),
  context: () => request<HouseholdContext>("/api/context"),
  setMode: (mode: HouseholdContext["mode"], durationMinutes?: number) =>
    request<HouseholdContext>("/api/context/mode", {
      method: "POST",
      body: JSON.stringify({
        mode,
        duration_minutes: durationMinutes,
      }),
    }),
  readNotification: (id: string) =>
    requestStatus(`/api/notifications/${id}/read`, { method: "PUT" }),
};
