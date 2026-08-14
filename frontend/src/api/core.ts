import type {
  Area,
  AreaInput,
  AuthStatus,
  Automation,
  AutomationPack,
  AutomationSuggestion,
  BackupSummary,
  CreateVirtualDeviceInput,
  Device,
  DeviceCertification,
  DeviceControlPolicy,
  DeviceDetail,
  Health,
  HistoryPoint,
  Home,
  Room,
  RoomInput,
  UpdateDeviceInput,
  Value,
  VirtualDeviceTemplateInfo,
  WorldOverview,
} from "../types";
import { request, requestStatus } from "./request";

export const coreApi = {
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
  deviceDetail: (id: string) =>
    request<DeviceDetail>(`/api/devices/${id}/details`),
  updateDevice: (id: string, input: UpdateDeviceInput) =>
    request<Device>(`/api/devices/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  updateDeviceControlPolicy: (
    id: string,
    controlPolicy: DeviceControlPolicy,
  ) =>
    request<Device>(`/api/devices/${id}/control-policy`, {
      method: "PUT",
      body: JSON.stringify({ control_policy: controlPolicy }),
    }),
  certifications: () =>
    request<DeviceCertification[]>("/api/certifications"),
  deviceCertification: (id: string) =>
    request<DeviceCertification>(`/api/devices/${id}/certification`),
  runDeviceCertification: (id: string) =>
    request<DeviceCertification>(`/api/devices/${id}/certification`, {
      method: "POST",
    }),
  deviceAutomationSuggestions: (id: string) =>
    request<AutomationSuggestion[]>(
      `/api/devices/${id}/automation-suggestions`,
    ),
  installDeviceAutomationSuggestion: (id: string, key: string) =>
    request<Automation[]>(
      `/api/devices/${id}/automation-suggestions/${encodeURIComponent(key)}`,
      { method: "POST" },
    ),
  automationPacks: () => request<AutomationPack[]>("/api/automation-packs"),
  installAutomationPack: (id: string) =>
    request<Automation[]>(
      `/api/automation-packs/${encodeURIComponent(id)}/install`,
      { method: "POST" },
    ),
  virtualDeviceTemplates: () =>
    request<VirtualDeviceTemplateInfo[]>("/api/virtual-devices/templates"),
  createVirtualDevice: (input: CreateVirtualDeviceInput) =>
    request<Device>("/api/virtual-devices", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  deleteVirtualDevice: (id: string) =>
    requestStatus(`/api/virtual-devices/${id}`, { method: "DELETE" }),
  createArea: (input: AreaInput) =>
    request<Area>("/api/areas", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateArea: (id: string, input: AreaInput) =>
    request<Area>(`/api/areas/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteArea: (id: string) =>
    requestStatus(`/api/areas/${id}`, { method: "DELETE" }),
  updateRoom: (id: string, input: RoomInput) =>
    request<Room>(`/api/rooms/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  history: (id: string, range = "24h") =>
    request<HistoryPoint[]>(
      `/api/history?capability_id=${id}&range=${range}`,
    ),
  command: (device: string, capability: string, value: Value) =>
    request(`/api/devices/${device}/capabilities/${capability}`, {
      method: "POST",
      body: JSON.stringify({ value }),
    }),
  protectedCommand: (device: string, capability: string, value: Value) =>
    request(
      `/api/devices/${device}/capabilities/${capability}/protected-command`,
      {
        method: "POST",
        body: JSON.stringify({ value }),
      },
    ),
};
