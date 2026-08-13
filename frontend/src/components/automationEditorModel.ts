import type { AppData } from "../appTypes";
import type { AutomationAction, MediaControlAction, NotificationPriority, Value } from "../types";

type Room = AppData["home"]["rooms"][number];
type Device = Room["devices"][number];
type Capability = Device["capabilities"][number];

export type AutomationSensor = {
  room: Room;
  device: Device;
  capability: Capability;
};

export type AutomationActionDraft = {
  type: AutomationAction["type"];
  capabilityId: string;
  message: string;
  notificationTitle: string;
  notificationPriority: NotificationPriority | "automatic";
  sceneId: string;
  restoreKey: string;
  mediaDevice: string;
  mediaCommand: MediaControlAction;
  speechDeviceId: string;
  speechLanguage: string;
  speechSlow: boolean;
  seconds: number;
  value: Value;
  conditionCapabilityId: string;
  conditionOperator: "equal" | "not_equal" | "greater_than" | "less_than";
  conditionValue: number;
  timeoutSeconds: number;
  thenSceneId: string;
  elseSceneId: string;
};

export type HouseholdMode = "home" | "away" | "night" | "holiday";

export function initialControlValue(capability?: Pick<Capability, "value" | "options">): Value {
  if (!capability) return true;
  if (Array.isArray(capability.value)) {
    return capability.value.length ? capability.value : capability.options.slice(0, 1);
  }
  if (typeof capability.value === "string" && capability.options.length) {
    return capability.options[0];
  }
  return capability.value;
}
