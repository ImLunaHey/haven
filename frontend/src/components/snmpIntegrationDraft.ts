import type {
  SnmpCapabilitySettings,
  SnmpDeviceSettings,
  SnmpDeviceSettingsInput,
  SnmpTrackerSettings,
} from "../types";

export type SnmpDeviceDraft = SnmpDeviceSettingsInput & {
  community_configured: boolean;
  auth_password_configured: boolean;
  privacy_password_configured: boolean;
  community: string;
  auth_password: string;
  privacy_password: string;
};

export function draftFromSettings(device: SnmpDeviceSettings): SnmpDeviceDraft {
  return {
    ...device,
    community: "",
    auth_password: "",
    privacy_password: "",
  };
}

export function newSnmpDevice(index: number): SnmpDeviceDraft {
  return {
    id: `snmp-device-${index}`,
    name: `SNMP device ${index}`,
    host: "",
    port: 161,
    version: "v2c",
    community: "",
    community_configured: false,
    username: "",
    auth_protocol: null,
    auth_password: "",
    auth_password_configured: false,
    privacy_protocol: null,
    privacy_password: "",
    privacy_password_configured: false,
    context_name: "",
    capabilities: [newSnmpCapability()],
    trackers: [],
  };
}

export function newSnmpCapability(): SnmpCapabilitySettings {
  return {
    name: "Reading",
    kind: "raw",
    oid: "",
    value_type: "number",
    unit: null,
    scale: 1,
    offset: 0,
    true_value: null,
    false_value: null,
    options: [],
    command: null,
  };
}

export function newSnmpTracker(index: number): SnmpTrackerSettings {
  return {
    id: `presence-${index}`,
    name: `Presence target ${index}`,
    base_oid: "",
    mac: "",
  };
}

export function inputFromDraft(device: SnmpDeviceDraft): SnmpDeviceSettingsInput {
  const { community_configured: _, auth_password_configured: __, privacy_password_configured: ___, ...input } = device;
  if (device.version !== "v3") {
    return {
      ...input,
      community: device.community || null,
      username: "",
      auth_protocol: null,
      auth_password: null,
      privacy_protocol: null,
      privacy_password: null,
      context_name: "",
    };
  }
  return {
    ...input,
    community: null,
    auth_password: device.auth_protocol ? device.auth_password || null : null,
    privacy_protocol: device.auth_protocol ? device.privacy_protocol : null,
    privacy_password: device.auth_protocol && device.privacy_protocol ? device.privacy_password || null : null,
  };
}

export function validSnmpDevice(device: SnmpDeviceDraft) {
  const credentials = device.version === "v3"
    ? device.username.trim().length > 0
      && (device.auth_protocol === null || device.auth_password.length > 0 || device.auth_password_configured)
      && (device.privacy_protocol === null || device.privacy_password.length > 0 || device.privacy_password_configured)
      && (device.privacy_protocol === null || device.auth_protocol !== null)
    : device.community.length > 0 || device.community_configured;
  return device.id.trim().length > 0
    && device.name.trim().length > 0
    && device.host.trim().length > 0
    && device.port > 0
    && credentials
    && (device.capabilities.length > 0 || device.trackers.length > 0)
    && device.capabilities.every((capability) => capability.name.trim() && capability.oid.trim())
    && device.trackers.every((tracker) => tracker.id.trim() && tracker.name.trim() && tracker.base_oid.trim() && /^([0-9a-f]{2}[:-]){5}[0-9a-f]{2}$/i.test(tracker.mac));
}
