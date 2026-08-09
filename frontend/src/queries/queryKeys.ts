export const queryKeys = {
  authStatus: ["auth-status"] as const,
  homeShell: ["home-shell"] as const,
  energyOverview: ["energy-overview"] as const,
  networkOverview: ["network-overview"] as const,
  cameras: ["cameras"] as const,
  cameraEventsRoot: ["camera-events"] as const,
  cameraEvents: (cameraId?: string, limit = 100) =>
    ["camera-events", cameraId ?? "all", limit] as const,
  media: ["media"] as const,
  mediaLibrary: ["media-library"] as const,
  mediaAutomationReadiness: ["media-automation-readiness"] as const,
  integrationControllers: ["integration-controllers"] as const,
  zigbeeCommissioning: ["zigbee-commissioning"] as const,
  zigbeeBackup: ["zigbee-backup"] as const,
  notifications: ["notifications"] as const,
  activity: ["activity"] as const,
  householdContext: ["household-context"] as const,
  schedules: ["schedules"] as const,
  health: ["health"] as const,
  nativeDiscovery: ["native-discovery"] as const,
  virtualDeviceTemplates: ["virtual-device-templates"] as const,
  deviceDetail: (deviceId?: string) => ["devices", deviceId, "details"] as const,
  deviceAutomationSuggestions: (deviceId?: string) =>
    ["devices", deviceId, "automation-suggestions"] as const,
  calendar: ["calendar"] as const,
  todos: ["todos"] as const,
  weather: (hours: number) => ["weather", hours] as const,
  automationRuns: (automationId: string) =>
    ["automations", automationId, "runs"] as const,
  history: (capabilityId?: string, range = "24h") =>
    ["history", capabilityId, range] as const,
};
