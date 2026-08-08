export type Value = number | boolean | string;
export type Capability = {
  id: string;
  kind: string;
  name: string;
  writable: boolean;
  unit?: string;
  value: Value;
  state_class?: "measurement" | "measurement_angle" | "total" | "total_increasing";
  options?: string[];
};
export type Device = {
  id: string;
  room_id: string;
  name: string;
  available: boolean;
  capabilities: Capability[];
  metadata?: {
    protocol?: string;
    integration?: string;
    address?: string;
    manufacturer?: string;
    model?: string;
    last_seen?: string;
  };
};
export type Room = { id: string; name: string; devices: Device[] };
export type Home = { id: string; name: string; rooms: Room[] };
export type Scene = {
  id: string;
  name: string;
  icon: string;
  actions: unknown[];
};
export type SceneAction = {
  device_id: string;
  capability_id: string;
  value: Value;
};
export type Automation = {
  id: string;
  name: string;
  enabled: boolean;
  trigger: AutomationTrigger;
  conditions?: AutomationCondition[];
  actions: AutomationAction[];
  cooldown_seconds: number;
  last_run?: string;
};
export type AutomationTrigger =
  | { type: "capability_changed"; capability_id: string }
  | { type: "numeric_above" | "numeric_below"; capability_id: string; value: number }
  | { type: "boolean_became_true" | "boolean_became_false"; capability_id: string }
  | { type: "time"; time: string; days: string[] }
  | { type: "manual" };
export type AutomationCondition =
  | {
      type: "comparison";
      capability_id: string;
      operator: "equal" | "not_equal" | "greater_than" | "less_than";
      value: Value;
    }
  | { type: "room_occupancy"; room_id: string; occupied: boolean }
  | { type: "time_range"; start: string; end: string }
  | { type: "household_mode"; mode: HouseholdContext["mode"] };
export type AutomationAction =
  | ({ type: "set_capability" } & SceneAction)
  | { type: "activate_scene"; scene_id: string }
  | { type: "create_notification" | "log_event"; message: string }
  | { type: "delay"; seconds: number };
export type AutomationInput = Omit<Automation, "id" | "last_run">;
export type AutomationRun = {
  id: string;
  automation_id: string;
  status: string;
  trigger: string;
  started_at: string;
  finished_at: string;
  actions_executed: number;
  error?: string;
};
export type Notification = {
  id: string;
  message: string;
  read: boolean;
  created_at: string;
};
export type ActivityEntry = {
  id: string;
  kind: "automation" | "scene" | "system" | "context";
  title: string;
  reason: string;
  outcome: string;
  created_at: string;
};
export type HouseholdContext = {
  mode: "home" | "away" | "night" | "holiday";
  occupied_rooms: string[];
  evidence: string;
  next_action: string;
  since: string;
  manual_until?: string;
};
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
  rssi?: number;
  observations: {
    kind: string;
    value: Value;
    unit?: string;
    writable?: boolean;
  }[];
};
export type ClaimDeviceInput = {
  address: string;
  room_id: string;
  name?: string;
};
export type HistoryPoint = {
  capability_id: string;
  timestamp: string;
  value: number;
};
export type RealtimeEvent =
  | {
      type: "state_changed";
      event: { device_id: string; capability_id: string; value: Value };
    }
  | { type: string; name?: string; message?: string };
