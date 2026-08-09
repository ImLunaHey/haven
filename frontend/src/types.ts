export type { CapabilityValue as Value } from "../../shared/generated/CapabilityValue";
export type { Capability } from "../../shared/generated/Capability";
export type { Device } from "../../shared/generated/Device";
export type { DeviceDetail } from "../../shared/generated/DeviceDetail";
export type { DeviceDiagnostic } from "../../shared/generated/DeviceDiagnostic";
export type { DeviceDiagnosticSeverity } from "../../shared/generated/DeviceDiagnosticSeverity";
export type { DeviceTimelineEvent } from "../../shared/generated/DeviceTimelineEvent";
export type { Room } from "../../shared/generated/Room";
export type { Area } from "../../shared/generated/Area";
export type { Home } from "../../shared/generated/Home";
export type { Scene } from "../../shared/generated/Scene";
export type { SceneAction } from "../../shared/generated/SceneAction";
export type { SceneInput } from "../../shared/generated/SceneInput";
export type { Automation } from "../../shared/generated/Automation";
export type { AutomationTrigger } from "../../shared/generated/AutomationTrigger";
export type { AutomationCondition } from "../../shared/generated/AutomationCondition";
export type { AutomationAction } from "../../shared/generated/AutomationAction";
export type { AutomationRun } from "../../shared/generated/AutomationRun";
export type { Notification } from "../../shared/generated/Notification";
export type { ActivityEntry } from "../../shared/generated/ActivityEntry";
export type { HouseholdContext } from "../../shared/generated/HouseholdContext";
export type { RealtimeEvent } from "../../shared/generated/RealtimeEvent";
export type { AuthStatus } from "../../shared/generated/AuthStatus";
export type { AuthenticatedUser } from "../../shared/generated/AuthenticatedUser";
export type { UserRole } from "../../shared/generated/UserRole";
export type { CalendarEvent } from "../../shared/generated/CalendarEvent";
export type { TodoItem } from "../../shared/generated/TodoItem";
export type { ConversationResponse } from "../../shared/generated/ConversationResponse";
export type { WeatherForecast } from "../../shared/generated/WeatherForecast";
export type { EnergyRole } from "../../shared/generated/EnergyRole";
export type { EnergySource } from "../../shared/generated/EnergySource";
export type { EnergyBreakdown } from "../../shared/generated/EnergyBreakdown";
export type { EnergyOverview } from "../../shared/generated/EnergyOverview";
export type { NetworkClient } from "../../shared/generated/NetworkClient";
export type { NetworkPort } from "../../shared/generated/NetworkPort";
export type { NetworkInfrastructure } from "../../shared/generated/NetworkInfrastructure";
export type { NetworkOverview } from "../../shared/generated/NetworkOverview";
export type { CameraChannel } from "../../shared/generated/CameraChannel";
export type { CameraDevice } from "../../shared/generated/CameraDevice";

import type { Automation } from "../../shared/generated/Automation";
import type { CapabilityValue } from "../../shared/generated/CapabilityValue";
export type AutomationInput = Omit<Automation, "id" | "last_run">;
export type Health = {
  status: string;
  database: string;
  uptime_seconds: number;
  integrations: Record<string, string>;
};
export type ScheduledRoutine = {
  id: string;
  name: string;
  time: string;
  scene: string;
  enabled: boolean;
  days: string[];
};
export type DiscoveredDevice = {
  address: string;
  name: string;
  protocol: string;
  last_seen: string;
  rssi: number | null;
  observations: {
    kind: string;
    value: CapabilityValue;
    unit?: string;
    writable?: boolean;
  }[];
};
export type ClaimDeviceInput = {
  address: string;
  room_id: string;
  name?: string;
};
export type AreaInput = { name: string };
export type RoomInput = { name: string; area_id: string | null };
export type CalendarEventInput = {
  title: string;
  start: string;
  end: string;
  all_day: boolean;
  location: string | null;
};
export type TodoInput = { title: string; completed: boolean; due: string | null };
export type HistoryPoint = {
  capability_id: string;
  timestamp: string;
  value: number;
};
export type BackupSummary = {
  restored_at: string;
  rooms: number;
  devices: number;
  automations: number;
  scenes: number;
  history_points: number;
};
